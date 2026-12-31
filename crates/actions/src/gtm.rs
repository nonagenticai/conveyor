#![forbid(unsafe_code)]
//! Wave E.7 (U8) — the GTM engine actions: plan, cadence, governed loop run, step, campaign and
//! diagnostics measurement.
//!
//! The engine is a governed loop over the existing conveyor actions (never a second action
//! registry, procedure store, run store, scheduler or CRM):
//!
//! * `gtm.plan_create` anchors one subject's plan to an approved, anchored strategy set, a
//!   programme and a project (the same anchor agreement `campaign.create` enforces) and writes
//!   no row when the set has no anchor, its anchor mismatches, or it is unapproved;
//! * `gtm.cadence_set` validates the five-field cron with the existing `store::schedule::Cron`
//!   parser and stores the next occurrence;
//! * `gtm.run_start` requires an APPROVED strategy set (its governed document is active and
//!   published with every claim and the brand identity approved under the canonical approval
//!   holds), a published canonical `gtm.loop` procedure (the same key and template in every
//!   tenant — each tenant materialises its own RLS-scoped row; no per-tenant fork) and creates
//!   one governed `run` row plus the `gtm_run` row;
//! * `gtm.run_step` records one step ONLY from a real, successful `action_invocation` row whose
//!   action the stage accepts; the stage vocabulary stops at qualification and handover (ruling
//!   26) and has no sales stage;
//! * `gtm.campaign_create` creates a campaign with the `realises` trace link to a published
//!   `course_of_action` element and its lead, failing closed without an approved strategy set,
//!   published element, anchor agreement or published campaign contract;
//! * `gtm.measurement_record` records the `analyse.*` action invocation that closes publish ->
//!   proof for a campaign, copying its action and input hash from the invocation row;
//! * `gtm.run_complete` closes the loop only when every required stage has a recorded step and a
//!   diagnostics measurement names the campaign.
//!
//! The engine never writes an approval row, never approves a claim or brand identity and never
//! decides a gate: approval request and decision stay human acts through the existing approval
//! actions.

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use conveyor_domain::{RunStatus, TenantId};
use conveyor_store as store;
use conveyor_store::campaign::NewLead;
use conveyor_store::trace_link::NewTraceLink;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::governance::trace::trace_error;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::views::{Page, PageIn};

/// The one canonical GTM loop procedure key, shared by tenant A and every client tenant.
pub const GTM_LOOP_PROCEDURE_KEY: &str = "gtm.loop";

/// The GTM loop stages, in order. There is no sales stage (ruling 26).
pub const GTM_STAGES: [&str; 7] = [
    "strategy",
    "research",
    "content_plan",
    "placement",
    "demand",
    "handover",
    "diagnostics",
];

/// The stages a completed loop must carry at least one step in (`handover` is recorded when a
/// lead is handed to the manual sales process).
const REQUIRED_STAGES: [&str; 6] = [
    "strategy",
    "research",
    "content_plan",
    "placement",
    "demand",
    "diagnostics",
];

/// The closed vocabulary of typed step references.
const REF_KINDS: [&str; 6] = [
    "campaign",
    "lead_card",
    "handover",
    "document",
    "model_element",
    "strategy_set",
];

fn recorded_actor(actor_id: Uuid) -> Option<Uuid> {
    (!actor_id.is_nil()).then_some(actor_id)
}

fn stage_index(stage: &str) -> Option<usize> {
    GTM_STAGES.iter().position(|candidate| *candidate == stage)
}

/// Whether `action` may perform a step of `stage`. The map is closed: it names the existing
/// capability actions the U8 definition sequences and nothing from a sales pipeline.
pub fn stage_accepts_action(stage: &str, action: &str) -> bool {
    match stage {
        "strategy" => matches!(action, "strategy.set_get" | "strategy.claim_use"),
        "research" => {
            action.starts_with("research.")
                || action.starts_with("webscraper.")
                || matches!(
                    action,
                    "analyse.site"
                        | "analyse.content"
                        | "analyse.app"
                        | "analyse.icp"
                        | "analyse.brand"
                        | "analyse.assess"
                        | "analyse.design_tokens"
                        | "analyse.environment"
                )
        }
        "content_plan" => {
            action.starts_with("produce.")
                || action.starts_with("decks.")
                || action.starts_with("blog.")
                || action.starts_with("media.")
                || action.starts_with("storyboards.")
                || action.starts_with("narration.")
                || action.starts_with("music.")
                || action.starts_with("captions.")
        }
        "placement" => {
            action.starts_with("site.")
                || matches!(
                    action,
                    "blog.publish"
                        | "blog.verify_start"
                        | "blog.verify_retrieval"
                        | "blog.pr_status"
                        | "documents.create"
                )
        }
        "demand" => matches!(
            action,
            "campaign.create"
                | "gtm.campaign_create"
                | "lead.capture"
                | "lead.intake"
                | "lead.qualify"
                | "email.send"
        ),
        "handover" => action == "lead.handover",
        "diagnostics" => action.starts_with("analyse."),
        _ => false,
    }
}

fn gtm_error(error: store::gtm::GtmStoreError, action: &str) -> ActionError {
    use store::gtm::GtmStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::ActivePlanExists => ActionError::new(
            409,
            "gtm_plan_exists",
            "an active GTM plan for this subject already exists in this tenant",
        ),
        E::LiveRunExists => ActionError::new(
            409,
            "gtm_run_live_exists",
            "this GTM plan already has a running loop; complete or fail it first",
        ),
        E::StepExists => ActionError::new(
            409,
            "gtm_step_exists",
            "this action invocation is already recorded as a step of the run",
        ),
        E::MeasurementExists => ActionError::new(
            409,
            "gtm_measurement_exists",
            "this action invocation already has a measurement",
        ),
        E::RunNotRunning => {
            ActionError::new(409, "gtm_run_not_running", "the GTM run is not running")
        }
    }
}

fn procedure_error(error: store::procedure::SopStoreError, action: &str) -> ActionError {
    match error {
        store::procedure::SopStoreError::Database(error) => store_error(error, action),
        other => {
            tracing::error!(%other, action, "gtm procedure read");
            ActionError::internal()
        }
    }
}

fn run_store_error(error: store::run::RunStoreError, action: &str) -> ActionError {
    use store::run::RunStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound => ActionError::resource_not_found("such run"),
        E::LiveRunExists => ActionError::new(
            409,
            "run_live_exists",
            "the entity already has a live governed run",
        ),
        E::Illegal(error) => ActionError::new(409, "run_transition", error.to_string()),
        other => {
            tracing::error!(%other, action, "gtm governed run");
            ActionError::internal()
        }
    }
}

fn campaign_store_error(error: store::campaign::CampaignStoreError, action: &str) -> ActionError {
    use store::campaign::CampaignStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::ListNotFound => ActionError::resource_not_found("such list"),
        E::ListBoardMismatch => invalid(
            "list_id",
            "invalid_value",
            "the lane is not on the given board",
        ),
        E::NoWorkPackage => invalid(
            "plan_id",
            "campaign_project_without_work_package",
            "a new campaign needs an open work package in the plan's project; add one with wbs.create first",
        ),
        E::Unanchored => invalid(
            "plan_id",
            "unanchored",
            "a campaign needs a programme and a project; this plan does not give both",
        ),
        E::Card(store::card::CardStoreError::Database(error)) => store_error(error, action),
        E::Card(store::card::CardStoreError::ListNotFound) => {
            ActionError::resource_not_found("such list")
        }
        other => {
            tracing::error!(%other, action, "gtm campaign store error");
            ActionError::internal()
        }
    }
}

// ── views ───────────────────────────────────────────────────────────────────────────────

/// One GTM plan as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmPlanOut {
    /// The plan id.
    pub id: Uuid,
    /// The subject.
    pub subject: String,
    /// The display title.
    pub title: String,
    /// The anchored strategy set.
    pub strategy_set_id: Uuid,
    /// The programme anchor.
    pub programme_id: Uuid,
    /// The project anchor.
    pub project_id: Uuid,
    /// The accountable seat.
    pub accountable_seat: Uuid,
    /// `active | retired`.
    pub status: String,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

fn plan_out(row: store::gtm::GtmPlanRecord) -> GtmPlanOut {
    GtmPlanOut {
        id: row.id,
        subject: row.subject,
        title: row.title,
        strategy_set_id: row.strategy_set_id,
        programme_id: row.programme_id,
        project_id: row.project_id,
        accountable_seat: row.accountable_seat,
        status: row.status,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

/// One cadence as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmCadenceOut {
    /// The cadence id.
    pub id: Uuid,
    /// The owning plan.
    pub plan_id: Uuid,
    /// The cadence name within the plan.
    pub name: String,
    /// The five-field cron expression.
    pub cron: String,
    /// Whether the cadence is enabled.
    pub enabled: bool,
    /// The next occurrence computed from the stored cron.
    pub next_run_at: DateTime<Utc>,
    /// When a loop last started from this cadence.
    pub last_run_at: Option<DateTime<Utc>>,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

fn cadence_out(row: store::gtm::GtmCadenceRecord) -> GtmCadenceOut {
    GtmCadenceOut {
        id: row.id,
        plan_id: row.plan_id,
        name: row.name,
        cron: row.cron,
        enabled: row.enabled,
        next_run_at: row.next_run_at,
        last_run_at: row.last_run_at,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

/// One GTM loop run as every read returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmRunOut {
    /// The GTM run id.
    pub id: Uuid,
    /// The plan the run executes.
    pub plan_id: Uuid,
    /// The cadence that started it, when one did.
    pub cadence_id: Option<Uuid>,
    /// The strategy set snapshot anchor.
    pub strategy_set_id: Uuid,
    /// The programme anchor.
    pub programme_id: Uuid,
    /// The project anchor.
    pub project_id: Uuid,
    /// The published `gtm.loop` procedure row the run pins.
    pub procedure_id: Uuid,
    /// The canonical procedure key (`gtm.loop`).
    pub procedure_key: String,
    /// The governed `run` row.
    pub governed_run_id: Option<Uuid>,
    /// `running | completed | failed | cancelled`.
    pub status: String,
    /// The current stage, or `complete`.
    pub current_stage: String,
    /// The campaign the engine created or measured, when one exists.
    pub campaign_id: Option<Uuid>,
    /// Failure class, when failed.
    pub error_class: Option<String>,
    /// Failure detail, when failed.
    pub error_message: Option<String>,
    /// When the run started.
    pub started_at: DateTime<Utc>,
    /// When the run reached completed or failed.
    pub completed_at: Option<DateTime<Utc>>,
    /// Row version.
    pub version: i64,
    /// Created at.
    pub created_at: DateTime<Utc>,
    /// Updated at.
    pub updated_at: DateTime<Utc>,
}

fn run_out(row: store::gtm::GtmRunRecord) -> GtmRunOut {
    GtmRunOut {
        id: row.id,
        plan_id: row.plan_id,
        cadence_id: row.cadence_id,
        strategy_set_id: row.strategy_set_id,
        programme_id: row.programme_id,
        project_id: row.project_id,
        procedure_id: row.procedure_id,
        procedure_key: row.procedure_key,
        governed_run_id: row.run_id,
        status: row.status,
        current_stage: row.current_stage,
        campaign_id: row.campaign_id,
        error_class: row.error_class,
        error_message: row.error_message,
        started_at: row.started_at,
        completed_at: row.completed_at,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

/// One recorded step.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmStepOut {
    /// The step row id.
    pub id: Uuid,
    /// The owning loop run.
    pub run_id: Uuid,
    /// The stage.
    pub stage: String,
    /// The action that performed the step.
    pub action: String,
    /// The `action_invocation` row, when still present after retention.
    pub action_invocation_id: Option<Uuid>,
    /// The invocation's canonical input hash.
    pub input_hash: String,
    /// Always `ok`.
    pub outcome: String,
    /// The typed reference kind, when one was recorded.
    pub ref_kind: Option<String>,
    /// The referenced row id, when one was recorded.
    pub ref_id: Option<Uuid>,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

fn step_out(row: store::gtm::GtmStepRecord) -> GtmStepOut {
    GtmStepOut {
        id: row.id,
        run_id: row.run_id,
        stage: row.stage,
        action: row.action,
        action_invocation_id: row.action_invocation_id,
        input_hash: row.input_hash,
        outcome: row.outcome,
        ref_kind: row.ref_kind,
        ref_id: row.ref_id,
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

/// One diagnostics measurement.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmMeasurementOut {
    /// The measurement row id.
    pub id: Uuid,
    /// The owning loop run.
    pub run_id: Uuid,
    /// The campaign measured.
    pub campaign_id: Uuid,
    /// The `analyse.*` invocation, when still present after retention.
    pub action_invocation_id: Option<Uuid>,
    /// The diagnostics action name.
    pub action: String,
    /// The invocation's canonical input hash.
    pub input_hash: String,
    /// Always `ok`.
    pub outcome: String,
    /// The stored page document measured, when named.
    pub document_id: Option<Uuid>,
    /// The caller's measurement summary object.
    pub metric: Value,
    /// An optional note.
    pub note: Option<String>,
    /// The recording user, when known.
    pub created_by: Option<Uuid>,
    /// Created at.
    pub created_at: DateTime<Utc>,
}

fn measurement_out(row: store::gtm::GtmMeasurementRecord) -> GtmMeasurementOut {
    GtmMeasurementOut {
        id: row.id,
        run_id: row.run_id,
        campaign_id: row.campaign_id,
        action_invocation_id: row.action_invocation_id,
        action: row.action,
        input_hash: row.input_hash,
        outcome: row.outcome,
        document_id: row.document_id,
        metric: row.metric,
        note: row.note,
        created_by: row.created_by,
        created_at: row.created_at,
    }
}

// ── inputs ──────────────────────────────────────────────────────────────────────────────

/// `gtm.plan_create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmPlanCreateIn {
    /// The subject the plan serves (e.g. `conveyor`); tenant A runs first.
    pub subject: String,
    /// Display title.
    pub title: String,
    /// The anchored strategy set the plan executes.
    pub strategy_set_id: Uuid,
    /// The programme anchor.
    pub programme_id: Uuid,
    /// The project anchor; it must belong to the programme.
    pub project_id: Uuid,
    /// The accountable seat (`app_user.id`), an active member of the tenant.
    pub accountable_seat: Uuid,
}

/// `gtm.plan_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmPlanGetIn {
    /// The plan id.
    pub plan_id: Uuid,
}

/// `gtm.plan_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmPlanListIn {
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `gtm.cadence_set` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmCadenceSetIn {
    /// The owning plan.
    pub plan_id: Uuid,
    /// The cadence name; `default` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The five-field cron expression.
    pub cron: String,
    /// Whether the cadence is enabled; `true` when absent.
    #[serde(default)]
    pub enabled: Option<bool>,
}

/// `gtm.cadence_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmCadenceGetIn {
    /// The cadence id.
    pub cadence_id: Uuid,
}

/// `gtm.cadence_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmCadenceListIn {
    /// Filter by plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_id: Option<Uuid>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `gtm.run_start` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmRunStartIn {
    /// The plan to run.
    pub plan_id: Uuid,
    /// The cadence starting the run, when one does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cadence_id: Option<Uuid>,
}

/// `gtm.run_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmRunGetIn {
    /// The GTM run id.
    pub gtm_run_id: Uuid,
}

/// `gtm.run_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmRunListIn {
    /// Filter by plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan_id: Option<Uuid>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `gtm.run_step_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GtmRunStepGetIn {
    /// The `gtm_run_step` row id.
    pub run_step_id: Uuid,
}

/// `gtm.run_step_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GtmRunStepListIn {
    /// Filter by run, when supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gtm_run_id: Option<Uuid>,
    /// Opaque cursor from the previous page; absent for the first page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Page size, default 50, max 200.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// `gtm.run_step` input: record one step from a real `action_invocation` row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmRunStepIn {
    /// The GTM run id.
    pub gtm_run_id: Uuid,
    /// The stage (`strategy | research | content_plan | placement | demand | handover | diagnostics`).
    pub stage: String,
    /// The `action_invocation` row that performed the step.
    pub action_invocation_id: Uuid,
    /// The typed reference kind, when the step names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_kind: Option<String>,
    /// The referenced row id, when the step names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ref_id: Option<Uuid>,
}

/// `gtm.run_complete` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmRunCompleteIn {
    /// The GTM run id.
    pub gtm_run_id: Uuid,
}

/// `gtm.run_fail` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmRunFailIn {
    /// The GTM run id.
    pub gtm_run_id: Uuid,
    /// The machine-readable failure class.
    pub error_class: String,
    /// The human-readable failure detail.
    pub error_message: String,
}

/// `gtm.campaign_create` input: the engine's campaign step, anchored to the plan.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmCampaignCreateIn {
    /// The plan whose approved strategy set, programme and project anchor the campaign.
    pub plan_id: Uuid,
    /// The GTM run requesting the campaign, when the engine requests it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gtm_run_id: Option<Uuid>,
    /// The campaign name.
    pub name: String,
    /// The reviewed campaign brief as a JSON object; `reviewed` must be `true`.
    pub brief: Value,
    /// The accountable marketing seat (`app_user.id`), an active member of the tenant.
    pub accountable_seat: Uuid,
    /// The published `course_of_action` model element the campaign realises.
    pub course_of_action_element_id: Uuid,
    /// The CRM board that carries the typed lead card.
    pub board_id: Uuid,
    /// The lane the lead card is born in.
    pub list_id: Uuid,
    /// The name of the lead produced by the campaign.
    pub lead_name: String,
    /// The lead's contact email, when one is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_email: Option<String>,
    /// Whether the lead consented to contact.
    #[serde(default)]
    pub lead_consent: bool,
    /// The lead source label; `campaign` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_source: Option<String>,
}

/// `gtm.measurement_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GtmMeasurementGetIn {
    /// The `gtm_measurement` row id.
    pub measurement_id: Uuid,
}

/// `gtm.measurement_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GtmMeasurementListIn {
    /// Filter by run, when supplied; absent lists every measurement in the tenant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gtm_run_id: Option<Uuid>,
    /// Opaque cursor from the previous page; absent for the first page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Page size, default 50, max 200.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// `gtm.measurement_record` input: the diagnostics measurement closing publish -> proof.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmMeasurementRecordIn {
    /// The GTM run the measurement closes.
    pub gtm_run_id: Uuid,
    /// The campaign measured; it must match the run's strategy set, programme and project.
    pub campaign_id: Uuid,
    /// The successful `analyse.*` action invocation that produced the measurement.
    pub action_invocation_id: Uuid,
    /// The stored page document measured, when the invocation read one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<Uuid>,
    /// The caller's measurement summary object; `{}` when absent.
    #[serde(default)]
    pub metric: Value,
    /// An optional note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// The campaign and its typed lead as `gtm.campaign_create` returns them.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GtmCampaignCreateOut {
    /// The plan that anchored the campaign.
    pub plan_id: Uuid,
    /// The written campaign row.
    pub campaign_id: Uuid,
    /// The campaign name.
    pub name: String,
    /// The accountable marketing seat.
    pub accountable_seat: Uuid,
    /// The campaign status.
    pub status: String,
    /// The approved strategy set the campaign executes.
    pub strategy_set_id: Uuid,
    /// The programme anchor.
    pub programme_id: Uuid,
    /// The project anchor.
    pub project_id: Uuid,
    /// The published course-of-action element.
    pub course_of_action_element_id: Uuid,
    /// The `campaign -> model_element` `realises` trace link written in the same transaction.
    pub realises_trace_link_id: Uuid,
    /// The written lead row.
    pub lead_id: Uuid,
    /// The typed lead card.
    pub lead_card_id: Uuid,
    /// The lead's display name.
    pub lead_name: String,
    /// The board the lead card sits on.
    pub board_id: Uuid,
    /// The lane the lead card was born in.
    pub list_id: Uuid,
    /// Whether the lead consented to contact.
    pub consent_to_contact: bool,
    /// The campaign row version.
    pub version: i64,
}

// ── shared checks ───────────────────────────────────────────────────────────────────────

fn page_cursor(cursor: Option<&str>) -> Result<Option<(DateTime<Utc>, Uuid)>, ActionError> {
    match cursor {
        None => Ok(None),
        Some(raw) => store::actions::decode_time_cursor(raw)
            .map(Some)
            .ok_or_else(|| {
                invalid(
                    "cursor",
                    "invalid_cursor",
                    "not a cursor this service issued",
                )
            }),
    }
}

/// Require an APPROVED strategy set whose anchor agrees with the plan's programme.
async fn require_approved_strategy_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    strategy_set_id: Uuid,
    programme_id: Uuid,
    programme_portfolio: Uuid,
    action: &str,
) -> Result<(), ActionError> {
    let approval = store::gtm::strategy_set_approval_tx(&mut *tx, tenant, strategy_set_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such strategy set"))?;
    if !approval.approved() {
        return Err(ActionError::new(
            409,
            "strategy_set_unapproved",
            format!(
                "strategy set {strategy_set_id} is not approved: its governed document must be \
                 active and published and every claim and the brand identity (when present) \
                 approved"
            ),
        ));
    }
    match (approval.programme_id, approval.portfolio_id) {
        (Some(set_programme), _) if set_programme == programme_id => Ok(()),
        (Some(set_programme), _) => Err(invalid(
            "strategy_set_id",
            "anchor_mismatch",
            format!(
                "strategy set {strategy_set_id} is anchored to programme {set_programme}, not \
                 {programme_id}"
            ),
        )),
        (None, Some(set_portfolio)) if set_portfolio == programme_portfolio => Ok(()),
        (None, Some(set_portfolio)) => Err(invalid(
            "strategy_set_id",
            "anchor_mismatch",
            format!(
                "strategy set {strategy_set_id} is anchored to portfolio {set_portfolio}, not the \
                 programme's portfolio {programme_portfolio}"
            ),
        )),
        (None, None) => Err(invalid(
            "strategy_set_id",
            "unanchored",
            "the strategy set must be anchored to a programme or a portfolio",
        )),
    }
}

/// Require a typed step reference to resolve inside the caller's tenant.
async fn require_ref_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    kind: &str,
    id: Uuid,
) -> Result<(), ActionError> {
    let action = ctx.action;
    if !REF_KINDS.contains(&kind) {
        return Err(invalid(
            "ref_kind",
            "invalid_value",
            format!("unknown ref_kind {kind:?}"),
        ));
    }
    match kind {
        "campaign" => {
            if store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| store_error(error, action))?
                .is_none()
            {
                return Err(ActionError::resource_not_found("such campaign"));
            }
        }
        "lead_card" => {
            if store::card::get_card_record_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| store_error(error, action))?
                .is_none()
            {
                return Err(ActionError::resource_not_found("such card"));
            }
        }
        "handover" => {
            if store::lead_handover::get_handover_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| store_error(error, action))?
                .is_none()
            {
                return Err(ActionError::resource_not_found("such handover"));
            }
        }
        "document" => {
            if store::document::get_document_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| crate::documents::document_error(error, action))?
                .is_none()
            {
                return Err(ActionError::resource_not_found("such document"));
            }
        }
        "model_element" => {
            if store::campaign::model_element_kind_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| store_error(error, action))?
                .is_none()
            {
                return Err(ActionError::resource_not_found("such model element"));
            }
        }
        "strategy_set" => {
            if store::gtm::strategy_set_approval_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| store_error(error, action))?
                .is_none()
            {
                return Err(ActionError::resource_not_found("such strategy set"));
            }
        }
        _ => unreachable!("REF_KINDS membership already checked"),
    }
    Ok(())
}

struct LeadWritten {
    lead: store::campaign::LeadRecord,
    card_id: Uuid,
}

/// Write the campaign's typed lead card and `lead` row, mirroring `campaign.create`.
#[allow(clippy::too_many_arguments)]
async fn write_lead_tx(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    board_id: Uuid,
    list_id: Uuid,
    campaign_id: Option<Uuid>,
    name: &str,
    email: Option<&str>,
    source: &str,
    accountable_seat: Uuid,
    consent_to_contact: bool,
    qualification: &Value,
) -> Result<LeadWritten, ActionError> {
    let fields = store::campaign::ensure_lead_fields_tx(&mut *conn, ctx.tenant, board_id)
        .await
        .map_err(|error| campaign_store_error(error, ctx.action))?;
    let meta = json!({
        "lead": true,
        "source": source,
        "campaign_id": campaign_id.map(|id| id.to_string()),
        "accountable_seat": accountable_seat.to_string(),
    });
    let card = store::campaign::insert_lead_card_tx(
        &mut *conn,
        ctx.tenant,
        board_id,
        list_id,
        name,
        Some(ctx.actor_id),
        &meta,
    )
    .await
    .map_err(|error| campaign_store_error(error, ctx.action))?;
    let qualified = qualification
        .get("qualified")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let values: [(&str, Value); 6] = [
        ("accountable_seat", json!(accountable_seat.to_string())),
        ("consent_to_contact", json!(consent_to_contact)),
        ("qualified", json!(qualified)),
        ("source", json!(source)),
        (
            "campaign_id",
            json!(campaign_id.map(|id| id.to_string()).unwrap_or_default()),
        ),
        ("email", json!(email.unwrap_or(""))),
    ];
    for (field_name, content) in values {
        let field_id = fields
            .get(field_name)
            .copied()
            .ok_or_else(ActionError::internal)?;
        store::campaign::set_lead_field_tx(&mut *conn, ctx.tenant, card.id, field_id, &content)
            .await
            .map_err(|error| campaign_store_error(error, ctx.action))?;
    }
    let lead = store::campaign::insert_lead_tx(
        &mut *conn,
        ctx.tenant,
        &NewLead {
            campaign_id,
            card_id: card.id,
            name: name.to_owned(),
            email: email.map(str::to_owned),
            source: source.to_owned(),
            accountable_seat,
            consent_to_contact,
            qualification: qualification.clone(),
        },
    )
    .await
    .map_err(|error| campaign_store_error(error, ctx.action))?;
    Ok(LeadWritten {
        lead,
        card_id: card.id,
    })
}

// ── plan ────────────────────────────────────────────────────────────────────────────────

/// Create one GTM engine plan anchored to an approved, anchored strategy set, programme and
/// project. A set with no anchor, a mismatched anchor or no approval is refused before any row
/// is written (WVE.7.6).
#[crate::action(
    name = "gtm.plan_create",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_plan_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmPlanCreateIn,
) -> Result<HandlerOutput<GtmPlanOut>, ActionError> {
    let action = "gtm.plan_create";
    let subject = input.subject.trim();
    if subject.is_empty() {
        return Err(invalid("subject", "required", "must not be empty"));
    }
    let title = input.title.trim();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    if !store::campaign::is_tenant_member_tx(&mut *tx, ctx.tenant, input.accountable_seat)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return Err(invalid(
            "accountable_seat",
            "invalid_value",
            "the accountable seat must be an active member of this tenant",
        ));
    }
    let programme_portfolio =
        store::campaign::programme_portfolio_tx(&mut *tx, ctx.tenant, input.programme_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such programme"))?;
    let project_anchor = store::campaign::project_anchor_tx(&mut *tx, ctx.tenant, input.project_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such project"))?;
    if project_anchor.programme_id != Some(input.programme_id) {
        return Err(invalid(
            "project_id",
            "anchor_mismatch",
            format!(
                "project {} is not in programme {}",
                input.project_id, input.programme_id
            ),
        ));
    }
    let set = store::gtm::strategy_set_approval_tx(&mut *tx, ctx.tenant, input.strategy_set_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such strategy set"))?;
    match (set.programme_id, set.portfolio_id) {
        (Some(set_programme), _) if set_programme == input.programme_id => {}
        (Some(set_programme), _) => {
            return Err(invalid(
                "strategy_set_id",
                "anchor_mismatch",
                format!(
                    "strategy set {} is anchored to programme {set_programme}, not {}",
                    input.strategy_set_id, input.programme_id
                ),
            ));
        }
        (None, Some(set_portfolio)) if set_portfolio == programme_portfolio => {}
        (None, Some(set_portfolio)) => {
            return Err(invalid(
                "strategy_set_id",
                "anchor_mismatch",
                format!(
                    "strategy set {} is anchored to portfolio {set_portfolio}, not the \
                     programme's portfolio {programme_portfolio}",
                    input.strategy_set_id
                ),
            ));
        }
        (None, None) => {
            return Err(invalid(
                "strategy_set_id",
                "unanchored",
                "the strategy set must be anchored to a programme or a portfolio",
            ));
        }
    }
    if !set.approved() {
        return Err(ActionError::new(
            409,
            "strategy_set_unapproved",
            format!(
                "strategy set {} is not approved: its governed document must be active and \
                 published and every claim and the brand identity (when present) approved",
                input.strategy_set_id
            ),
        ));
    }
    let record = store::gtm::insert_plan_tx(
        &mut *tx,
        ctx.tenant,
        &store::gtm::NewGtmPlan {
            subject,
            title,
            strategy_set_id: input.strategy_set_id,
            programme_id: input.programme_id,
            project_id: input.project_id,
            accountable_seat: input.accountable_seat,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| gtm_error(error, action))?;
    Ok(HandlerOutput::created(plan_out(record)))
}

/// Read one GTM plan.
#[crate::action(
    name = "gtm.plan_get",
    version = 1,
    kind = "internal",
    scopes = ["processes:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_plan_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmPlanGetIn,
) -> Result<HandlerOutput<GtmPlanOut>, ActionError> {
    let action = "gtm.plan_get";
    let record = store::gtm::get_plan_tx(&mut *tx, ctx.tenant, input.plan_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such GTM plan"))?;
    Ok(HandlerOutput::ok(plan_out(record)))
}

/// One page of GTM plans, newest first.
#[crate::action(
    name = "gtm.plan_list",
    version = 1,
    kind = "internal",
    scopes = ["processes:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_plan_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmPlanListIn,
) -> Result<Page<GtmPlanOut>, ActionError> {
    let action = "gtm.plan_list";
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = page_cursor(input.page.cursor.as_deref())?;
    let mut rows = store::gtm::list_plans_tx(&mut *tx, ctx.tenant, cursor, limit + 1)
        .await
        .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(plan_out).collect(),
        next_cursor,
    })
}

// ── cadence ─────────────────────────────────────────────────────────────────────────────

/// Insert or replace a plan's cron cadence; the existing schedule cron parser validates it.
#[crate::action(
    name = "gtm.cadence_set",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_cadence_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmCadenceSetIn,
) -> Result<HandlerOutput<GtmCadenceOut>, ActionError> {
    let action = "gtm.cadence_set";
    let plan = store::gtm::get_plan_tx(&mut *tx, ctx.tenant, input.plan_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such GTM plan"))?;
    if plan.status != "active" {
        return Err(ActionError::new(
            409,
            "gtm_plan_not_active",
            "a retired GTM plan cannot take a cadence",
        ));
    }
    let name = input
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or("default");
    let cron_text = input.cron.trim();
    let cron = store::schedule::Cron::parse(cron_text)
        .map_err(|error| invalid("cron", "invalid_value", error.to_string()))?;
    let next_run_at = cron
        .next_after(Utc::now())
        .map_err(|error| invalid("cron", "invalid_value", error.to_string()))?;
    let enabled = input.enabled.unwrap_or(true);
    let record = store::gtm::upsert_cadence_tx(
        &mut *tx,
        ctx.tenant,
        &store::gtm::NewGtmCadence {
            plan_id: input.plan_id,
            name,
            cron: cron_text,
            enabled,
            next_run_at,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| store_error(error, action))?;
    Ok(HandlerOutput::ok(cadence_out(record)))
}

/// Read one cadence.
#[crate::action(
    name = "gtm.cadence_get",
    version = 1,
    kind = "internal",
    scopes = ["processes:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_cadence_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmCadenceGetIn,
) -> Result<HandlerOutput<GtmCadenceOut>, ActionError> {
    let action = "gtm.cadence_get";
    let record = store::gtm::get_cadence_tx(&mut *tx, ctx.tenant, input.cadence_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such cadence"))?;
    Ok(HandlerOutput::ok(cadence_out(record)))
}

/// One page of cadences, optionally for one plan, newest first.
#[crate::action(
    name = "gtm.cadence_list",
    version = 1,
    kind = "internal",
    scopes = ["processes:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_cadence_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmCadenceListIn,
) -> Result<Page<GtmCadenceOut>, ActionError> {
    let action = "gtm.cadence_list";
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = page_cursor(input.page.cursor.as_deref())?;
    let mut rows =
        store::gtm::list_cadences_tx(&mut *tx, ctx.tenant, input.plan_id, cursor, limit + 1)
            .await
            .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(cadence_out).collect(),
        next_cursor,
    })
}

// ── run ─────────────────────────────────────────────────────────────────────────────────

/// Start one governed GTM loop: approved strategy set, published `gtm.loop` procedure, one
/// governed `run` row and one `gtm_run` row in a single transaction.
#[crate::action(
    name = "gtm.run_start",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_run_start(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmRunStartIn,
) -> Result<HandlerOutput<GtmRunOut>, ActionError> {
    let action = "gtm.run_start";
    let plan = store::gtm::get_plan_tx(&mut *tx, ctx.tenant, input.plan_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such GTM plan"))?;
    if plan.status != "active" {
        return Err(ActionError::new(
            409,
            "gtm_plan_not_active",
            "a retired GTM plan cannot start a loop",
        ));
    }
    let programme_portfolio =
        store::campaign::programme_portfolio_tx(&mut *tx, ctx.tenant, plan.programme_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such programme"))?;
    require_approved_strategy_tx(
        &mut *tx,
        ctx.tenant,
        plan.strategy_set_id,
        plan.programme_id,
        programme_portfolio,
        action,
    )
    .await?;
    let procedure =
        store::procedure::published_by_key_tx(&mut *tx, ctx.tenant, GTM_LOOP_PROCEDURE_KEY)
            .await
            .map_err(|error| procedure_error(error, action))?
            .ok_or_else(|| {
                ActionError::new(
                    409,
                    "gtm_procedure_missing",
                    format!(
                        "no published procedure {GTM_LOOP_PROCEDURE_KEY:?} for this tenant; \
                         publish the governed GTM loop procedure before starting the engine"
                    ),
                )
            })?;
    let cadence_next_run = if let Some(cadence_id) = input.cadence_id {
        let cadence = store::gtm::get_cadence_tx(&mut *tx, ctx.tenant, cadence_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such cadence"))?;
        if cadence.plan_id != plan.id {
            return Err(invalid(
                "cadence_id",
                "invalid_value",
                "the cadence does not belong to this plan",
            ));
        }
        if !cadence.enabled {
            return Err(ActionError::new(
                409,
                "gtm_cadence_disabled",
                "a disabled cadence cannot start a GTM loop",
            ));
        }
        let cron = store::schedule::Cron::parse(&cadence.cron)
            .map_err(|error| invalid("cadence_id", "invalid_value", error.to_string()))?;
        let next = cron
            .next_after(Utc::now())
            .map_err(|error| invalid("cadence_id", "invalid_value", error.to_string()))?;
        Some((cadence_id, next))
    } else {
        None
    };

    let mut new_run = store::run::NewRun::new(plan.project_id, None);
    new_run.correlation_id = Some(Uuid::now_v7());
    new_run.inputs = json!({
        "gtm_plan_id": plan.id,
        "strategy_set_id": plan.strategy_set_id,
        "procedure_key": GTM_LOOP_PROCEDURE_KEY,
    });
    let governed = store::run::insert_run_tx(&mut *tx, ctx.tenant, &new_run)
        .await
        .map_err(|error| run_store_error(error, action))?;
    store::run::transition_run_tx(&mut *tx, ctx.tenant, governed.id, RunStatus::Running)
        .await
        .map_err(|error| run_store_error(error, action))?;

    let record = store::gtm::insert_run_tx(
        &mut *tx,
        ctx.tenant,
        &store::gtm::NewGtmRun {
            plan_id: plan.id,
            cadence_id: input.cadence_id,
            strategy_set_id: plan.strategy_set_id,
            programme_id: plan.programme_id,
            project_id: plan.project_id,
            procedure_id: procedure.id,
            procedure_key: GTM_LOOP_PROCEDURE_KEY,
            run_id: governed.id,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| gtm_error(error, action))?;

    if let Some((cadence_id, next_run_at)) = cadence_next_run {
        store::gtm::mark_cadence_run_tx(&mut *tx, ctx.tenant, cadence_id, next_run_at)
            .await
            .map_err(|error| store_error(error, action))?;
    }
    Ok(HandlerOutput::created(run_out(record)))
}

/// Read one GTM loop run.
#[crate::action(
    name = "gtm.run_get",
    version = 1,
    kind = "internal",
    scopes = ["processes:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_run_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmRunGetIn,
) -> Result<HandlerOutput<GtmRunOut>, ActionError> {
    let action = "gtm.run_get";
    let record = store::gtm::get_run_tx(&mut *tx, ctx.tenant, input.gtm_run_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such GTM run"))?;
    Ok(HandlerOutput::ok(run_out(record)))
}

/// One page of GTM loop runs, optionally for one plan, newest first.
#[crate::action(
    name = "gtm.run_list",
    version = 1,
    kind = "internal",
    scopes = ["processes:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_run_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmRunListIn,
) -> Result<Page<GtmRunOut>, ActionError> {
    let action = "gtm.run_list";
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = page_cursor(input.page.cursor.as_deref())?;
    let mut rows = store::gtm::list_runs_tx(&mut *tx, ctx.tenant, input.plan_id, cursor, limit + 1)
        .await
        .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(run_out).collect(),
        next_cursor,
    })
}

/// Read one recorded GTM loop step.
#[crate::action(
    name = "gtm.run_step_get",
    version = 1,
    kind = "internal",
    scopes = ["processes:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_run_step_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmRunStepGetIn,
) -> Result<HandlerOutput<GtmStepOut>, ActionError> {
    let action = "gtm.run_step_get";
    let record = store::gtm::get_step_tx(&mut *tx, ctx.tenant, input.run_step_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such GTM run step"))?;
    Ok(HandlerOutput::ok(step_out(record)))
}

/// One page of recorded GTM loop steps, optionally for one run, newest first.
#[crate::action(
    name = "gtm.run_step_list",
    version = 1,
    kind = "internal",
    scopes = ["processes:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_run_step_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmRunStepListIn,
) -> Result<Page<GtmStepOut>, ActionError> {
    let action = "gtm.run_step_list";
    let limit = store::actions::clamp_limit(input.limit);
    let cursor = page_cursor(input.cursor.as_deref())?;
    let mut rows =
        store::gtm::list_steps_page_tx(&mut *tx, ctx.tenant, input.gtm_run_id, cursor, limit + 1)
            .await
            .map_err(|error| store_error(error, action))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(step_out).collect(),
        next_cursor,
    })
}

/// Record one loop step from a real, successful `action_invocation` row.
#[crate::action(
    name = "gtm.run_step",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_run_step(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmRunStepIn,
) -> Result<HandlerOutput<GtmStepOut>, ActionError> {
    let action = "gtm.run_step";
    let run = store::gtm::get_run_tx(&mut *tx, ctx.tenant, input.gtm_run_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such GTM run"))?;
    if run.status != "running" {
        return Err(ActionError::new(
            409,
            "gtm_run_not_running",
            format!("the GTM run is {}; no step can be recorded", run.status),
        ));
    }
    let Some(index) = stage_index(&input.stage) else {
        return Err(invalid(
            "stage",
            "invalid_value",
            format!("stage must be one of {}", GTM_STAGES.join(", ")),
        ));
    };
    match (input.ref_kind.as_deref(), input.ref_id) {
        (None, None) => {}
        (Some(kind), Some(id)) => require_ref_tx(&mut *tx, &ctx, kind, id).await?,
        _ => {
            return Err(invalid(
                "ref_kind",
                "invalid_value",
                "name both ref_kind and ref_id, or neither",
            ));
        }
    }
    if input.stage == "handover" && input.ref_kind.as_deref() != Some("handover") {
        return Err(invalid(
            "ref_kind",
            "handover_required",
            "a handover step must reference the lead_handover row it records",
        ));
    }
    let steps = store::gtm::list_steps_tx(&mut *tx, ctx.tenant, run.id)
        .await
        .map_err(|error| store_error(error, action))?;
    let previous = match steps.last() {
        Some(step) => stage_index(&step.stage).unwrap_or(0),
        None => {
            if input.stage != "strategy" {
                return Err(ActionError::new(
                    409,
                    "stage_out_of_order",
                    "the first step of a GTM loop must be strategy",
                ));
            }
            0
        }
    };
    if index < previous {
        return Err(ActionError::new(
            409,
            "stage_out_of_order",
            format!(
                "stage {:?} cannot follow {:?}; the loop runs strategy -> research -> \
                 content_plan -> placement -> demand -> handover -> diagnostics",
                input.stage,
                steps
                    .last()
                    .map(|step| step.stage.as_str())
                    .unwrap_or("strategy")
            ),
        ));
    }
    let invocation =
        store::gtm::get_invocation_tx(&mut *tx, ctx.tenant, input.action_invocation_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| {
                ActionError::new(
                    409,
                    "action_invocation_missing",
                    format!(
                        "action_invocation {} does not exist in this tenant; a step must name the \
                     action invocation that performed it",
                        input.action_invocation_id
                    ),
                )
            })?;
    if invocation.outcome != "ok" {
        return Err(ActionError::new(
            409,
            "action_invocation_failed",
            format!(
                "action invocation {} ended {}; only a successful invocation is a step",
                invocation.id, invocation.outcome
            ),
        ));
    }
    if !stage_accepts_action(&input.stage, &invocation.action) {
        return Err(ActionError::new(
            422,
            "stage_action_mismatch",
            format!(
                "stage {:?} does not accept action {:?}",
                input.stage, invocation.action
            ),
        ));
    }
    let record = store::gtm::insert_step_tx(
        &mut *tx,
        ctx.tenant,
        &store::gtm::NewGtmStep {
            run_id: run.id,
            stage: &input.stage,
            action: &invocation.action,
            action_invocation_id: invocation.id,
            input_hash: &invocation.input_hash,
            ref_kind: input.ref_kind.as_deref(),
            ref_id: input.ref_id,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| gtm_error(error, action))?;
    if index > previous || steps.is_empty() {
        let moved = store::gtm::set_run_stage_tx(&mut *tx, ctx.tenant, run.id, &input.stage)
            .await
            .map_err(|error| store_error(error, action))?;
        if moved.is_none() {
            return Err(ActionError::new(
                409,
                "gtm_run_not_running",
                "the GTM run stopped while the step was being recorded",
            ));
        }
    }
    Ok(HandlerOutput::created(step_out(record)))
}

/// Close a GTM loop: every required stage has a real step and a diagnostics measurement names
/// the campaign; the governed run succeeds in the same transaction.
#[crate::action(
    name = "gtm.run_complete",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_run_complete(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmRunCompleteIn,
) -> Result<HandlerOutput<GtmRunOut>, ActionError> {
    let action = "gtm.run_complete";
    let run = store::gtm::get_run_tx(&mut *tx, ctx.tenant, input.gtm_run_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such GTM run"))?;
    if run.status != "running" {
        return Err(ActionError::new(
            409,
            "gtm_run_not_running",
            format!("the GTM run is {}; it cannot complete", run.status),
        ));
    }
    let programme_portfolio =
        store::campaign::programme_portfolio_tx(&mut *tx, ctx.tenant, run.programme_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such programme"))?;
    require_approved_strategy_tx(
        &mut *tx,
        ctx.tenant,
        run.strategy_set_id,
        run.programme_id,
        programme_portfolio,
        action,
    )
    .await?;
    let steps = store::gtm::list_steps_tx(&mut *tx, ctx.tenant, run.id)
        .await
        .map_err(|error| store_error(error, action))?;
    let stages: BTreeSet<&str> = steps.iter().map(|step| step.stage.as_str()).collect();
    let missing: Vec<&str> = REQUIRED_STAGES
        .iter()
        .copied()
        .filter(|stage| !stages.contains(stage))
        .collect();
    if !missing.is_empty() {
        return Err(ActionError::new(
            409,
            "gtm_run_incomplete",
            format!(
                "the GTM loop has no recorded step in required stage(s): {}",
                missing.join(", ")
            ),
        ));
    }
    let Some(campaign_id) = run.campaign_id else {
        return Err(ActionError::new(
            409,
            "gtm_campaign_missing",
            "the GTM loop has no campaign; create one with gtm.campaign_create before closing",
        ));
    };
    let measurements = store::gtm::list_measurements_tx(&mut *tx, ctx.tenant, run.id)
        .await
        .map_err(|error| store_error(error, action))?;
    if !measurements
        .iter()
        .any(|measurement| measurement.campaign_id == campaign_id)
    {
        return Err(ActionError::new(
            409,
            "gtm_measurement_missing",
            format!(
                "the GTM loop has no diagnostics measurement for campaign {campaign_id}; record \
                 an analyse.* invocation with gtm.measurement_record before closing"
            ),
        ));
    }
    if let Some(governed_id) = run.run_id {
        store::run::transition_run_tx(&mut *tx, ctx.tenant, governed_id, RunStatus::Succeeded)
            .await
            .map_err(|error| run_store_error(error, action))?;
    }
    let record = store::gtm::complete_run_tx(&mut *tx, ctx.tenant, run.id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "gtm_run_not_running",
                "the GTM run stopped while it was completing",
            )
        })?;
    Ok(HandlerOutput::ok(run_out(record)))
}

/// Fail a running GTM loop and its governed run, recording the failure class and detail.
#[crate::action(
    name = "gtm.run_fail",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_run_fail(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmRunFailIn,
) -> Result<HandlerOutput<GtmRunOut>, ActionError> {
    let action = "gtm.run_fail";
    let class = input.error_class.trim();
    if class.is_empty() {
        return Err(invalid("error_class", "required", "must not be empty"));
    }
    let message = input.error_message.trim();
    if message.is_empty() {
        return Err(invalid("error_message", "required", "must not be empty"));
    }
    let run = store::gtm::get_run_tx(&mut *tx, ctx.tenant, input.gtm_run_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such GTM run"))?;
    if run.status != "running" {
        return Err(ActionError::new(
            409,
            "gtm_run_not_running",
            format!("the GTM run is {}; it cannot fail", run.status),
        ));
    }
    if let Some(governed_id) = run.run_id {
        store::run::fail_run_tx(
            &mut *tx,
            ctx.tenant,
            governed_id,
            Some(class),
            Some(message),
        )
        .await
        .map_err(|error| run_store_error(error, action))?;
    }
    let record = store::gtm::fail_run_tx(&mut *tx, ctx.tenant, run.id, class, message)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "gtm_run_not_running",
                "the GTM run stopped while it was failing",
            )
        })?;
    Ok(HandlerOutput::ok(run_out(record)))
}

// ── campaign ────────────────────────────────────────────────────────────────────────────

/// Create the engine's campaign against the plan's approved strategy set and a published
/// `course_of_action` element; the `realises` trace link and the typed lead are written in the
/// same transaction. Fails closed on any missing anchor, unapproved set, unpublished element or
/// missing campaign contract.
#[crate::action(
    name = "gtm.campaign_create",
    version = 1,
    kind = "internal",
    scopes = ["cards:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_campaign_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmCampaignCreateIn,
) -> Result<HandlerOutput<GtmCampaignCreateOut>, ActionError> {
    let action = "gtm.campaign_create";
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid("name", "required", "must not be empty"));
    }
    if !input.brief.is_object()
        || input.brief.get("reviewed").and_then(Value::as_bool) != Some(true)
    {
        return Err(invalid(
            "brief",
            "not_reviewed",
            "a campaign brief must be a JSON object with `reviewed: true`",
        ));
    }
    let lead_name = input.lead_name.trim();
    if lead_name.is_empty() {
        return Err(invalid("lead_name", "required", "must not be empty"));
    }
    if !store::campaign::is_tenant_member_tx(&mut *tx, ctx.tenant, input.accountable_seat)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return Err(invalid(
            "accountable_seat",
            "invalid_value",
            "the accountable seat must be an active member of this tenant",
        ));
    }
    let plan = store::gtm::get_plan_tx(&mut *tx, ctx.tenant, input.plan_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such GTM plan"))?;
    if plan.status != "active" {
        return Err(ActionError::new(
            409,
            "gtm_plan_not_active",
            "a retired GTM plan cannot create a campaign",
        ));
    }
    if let Some(gtm_run_id) = input.gtm_run_id {
        let run = store::gtm::get_run_tx(&mut *tx, ctx.tenant, gtm_run_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such GTM run"))?;
        if run.plan_id != plan.id {
            return Err(invalid(
                "gtm_run_id",
                "invalid_value",
                "the GTM run belongs to another plan",
            ));
        }
        if run.status != "running" {
            return Err(ActionError::new(
                409,
                "gtm_run_not_running",
                format!(
                    "the GTM run is {}; no campaign can be created for it",
                    run.status
                ),
            ));
        }
        if run.strategy_set_id != plan.strategy_set_id
            || run.programme_id != plan.programme_id
            || run.project_id != plan.project_id
        {
            return Err(ActionError::new(
                409,
                "gtm_run_anchor_mismatch",
                "the GTM run's anchors do not match the plan's anchors",
            ));
        }
    }
    let programme_portfolio =
        store::campaign::programme_portfolio_tx(&mut *tx, ctx.tenant, plan.programme_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| ActionError::resource_not_found("such programme"))?;
    let project_anchor = store::campaign::project_anchor_tx(&mut *tx, ctx.tenant, plan.project_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such project"))?;
    if project_anchor.programme_id != Some(plan.programme_id) {
        return Err(invalid(
            "plan_id",
            "anchor_mismatch",
            format!(
                "project {} is not in programme {}",
                plan.project_id, plan.programme_id
            ),
        ));
    }
    require_approved_strategy_tx(
        &mut *tx,
        ctx.tenant,
        plan.strategy_set_id,
        plan.programme_id,
        programme_portfolio,
        action,
    )
    .await?;
    let (element_kind, element_model_id) = store::campaign::model_element_kind_tx(
        &mut *tx,
        ctx.tenant,
        input.course_of_action_element_id,
    )
    .await
    .map_err(|error| store_error(error, action))?
    .ok_or_else(|| ActionError::resource_not_found("such course-of-action element"))?;
    if element_kind != "course_of_action" {
        return Err(invalid(
            "course_of_action_element_id",
            "not_course_of_action",
            format!(
                "model element {} is kind {element_kind:?}, not course_of_action",
                input.course_of_action_element_id
            ),
        ));
    }
    if store::campaign::published_model_element_revision_tx(
        &mut *tx,
        ctx.tenant,
        element_model_id,
        input.course_of_action_element_id,
    )
    .await
    .map_err(|error| store_error(error, action))?
    .is_none()
    {
        return Err(invalid(
            "course_of_action_element_id",
            "unpublished",
            format!(
                "model element {} is not in a published model revision",
                input.course_of_action_element_id
            ),
        ));
    }
    if let Some(model_anchor) =
        store::campaign::model_anchors_tx(&mut *tx, ctx.tenant, element_model_id)
            .await
            .map_err(|error| store_error(error, action))?
    {
        if let Some(model_programme) = model_anchor.programme_id
            && model_programme != plan.programme_id
        {
            return Err(invalid(
                "course_of_action_element_id",
                "anchor_mismatch",
                format!(
                    "the course-of-action model {element_model_id} is anchored to programme \
                     {model_programme}, not {}",
                    plan.programme_id
                ),
            ));
        }
        if let Some(model_portfolio) = model_anchor.portfolio_id
            && model_portfolio != programme_portfolio
        {
            return Err(invalid(
                "course_of_action_element_id",
                "anchor_mismatch",
                format!(
                    "the course-of-action model {element_model_id} is anchored to portfolio \
                     {model_portfolio}, not the programme's portfolio {programme_portfolio}"
                ),
            ));
        }
    }
    if store::campaign::published_campaign_contract_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_error(error, action))?
        .is_none()
    {
        return Err(ActionError::new(
            409,
            "campaign_contract_missing",
            "no published campaign contract for this tenant; gtm.campaign_create fails closed \
             before any model call",
        ));
    }
    let campaign = store::campaign::insert_campaign_tx(
        &mut *tx,
        ctx.tenant,
        name,
        &input.brief,
        input.accountable_seat,
        plan.programme_id,
        plan.project_id,
        plan.strategy_set_id,
    )
    .await
    .map_err(|error| campaign_store_error(error, action))?;
    let trace_link = store::trace_link::insert_trace_link_tx(
        &mut *tx,
        ctx.tenant,
        &NewTraceLink {
            from_type: "campaign".to_owned(),
            from_id: campaign.id,
            to_type: "model_element".to_owned(),
            to_id: input.course_of_action_element_id,
            kind: "realises".to_owned(),
            meta: json!({
                "gtm_plan_id": plan.id,
                "gtm_run_id": input.gtm_run_id,
            }),
        },
    )
    .await
    .map_err(|error| trace_error(error, action))?;
    let source = input
        .lead_source
        .as_deref()
        .map(str::trim)
        .filter(|source| !source.is_empty())
        .unwrap_or("campaign");
    let lead = write_lead_tx(
        &mut *tx,
        &ctx,
        input.board_id,
        input.list_id,
        Some(campaign.id),
        lead_name,
        input.lead_email.as_deref(),
        source,
        input.accountable_seat,
        input.lead_consent,
        &json!({}),
    )
    .await?;
    store::campaign::set_campaign_lead_card_tx(&mut *tx, ctx.tenant, campaign.id, lead.card_id)
        .await
        .map_err(|error| store_error(error, action))?;
    if let Some(gtm_run_id) = input.gtm_run_id {
        let attached =
            store::gtm::set_run_campaign_tx(&mut *tx, ctx.tenant, gtm_run_id, campaign.id)
                .await
                .map_err(|error| store_error(error, action))?;
        if attached.is_none() {
            return Err(ActionError::new(
                409,
                "gtm_run_campaign_conflict",
                "the GTM run already names a different campaign",
            ));
        }
    }
    Ok(HandlerOutput::created(GtmCampaignCreateOut {
        plan_id: plan.id,
        campaign_id: campaign.id,
        name: campaign.name,
        accountable_seat: campaign.accountable_seat,
        status: campaign.status,
        strategy_set_id: plan.strategy_set_id,
        programme_id: plan.programme_id,
        project_id: plan.project_id,
        course_of_action_element_id: input.course_of_action_element_id,
        realises_trace_link_id: trace_link.id,
        lead_id: lead.lead.id,
        lead_card_id: lead.card_id,
        lead_name: lead.lead.name,
        board_id: input.board_id,
        list_id: input.list_id,
        consent_to_contact: lead.lead.consent_to_contact,
        version: campaign.version,
    }))
}

// ── measurement ─────────────────────────────────────────────────────────────────────────

/// Record the diagnostics measurement that closes publish -> proof, copied from a real
/// successful `analyse.*` action invocation row (never a fabricated report).
#[crate::action(
    name = "gtm.measurement_record",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_measurement_record(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmMeasurementRecordIn,
) -> Result<HandlerOutput<GtmMeasurementOut>, ActionError> {
    let action = "gtm.measurement_record";
    let run = store::gtm::get_run_tx(&mut *tx, ctx.tenant, input.gtm_run_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such GTM run"))?;
    if run.status != "running" {
        return Err(ActionError::new(
            409,
            "gtm_run_not_running",
            format!(
                "the GTM run is {}; no measurement can be recorded",
                run.status
            ),
        ));
    }
    let campaign = store::campaign::get_campaign_tx(&mut *tx, ctx.tenant, input.campaign_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such campaign"))?;
    if campaign.strategy_set_id != Some(run.strategy_set_id)
        || campaign.programme_id != Some(run.programme_id)
        || campaign.project_id != Some(run.project_id)
    {
        return Err(ActionError::new(
            409,
            "campaign_anchor_mismatch",
            "the campaign's strategy set, programme and project do not match the GTM run",
        ));
    }
    if let Some(existing) = run.campaign_id
        && existing != input.campaign_id
    {
        return Err(ActionError::new(
            409,
            "campaign_mismatch",
            format!(
                "the GTM run names campaign {existing}, not {}",
                input.campaign_id
            ),
        ));
    }
    let invocation =
        store::gtm::get_invocation_tx(&mut *tx, ctx.tenant, input.action_invocation_id)
            .await
            .map_err(|error| store_error(error, action))?
            .ok_or_else(|| {
                ActionError::new(
                    409,
                    "action_invocation_missing",
                    format!(
                        "action_invocation {} does not exist in this tenant",
                        input.action_invocation_id
                    ),
                )
            })?;
    if invocation.outcome != "ok" {
        return Err(ActionError::new(
            409,
            "action_invocation_failed",
            format!(
                "action invocation {} ended {}; a measurement needs a successful diagnostics \
                 invocation",
                invocation.id, invocation.outcome
            ),
        ));
    }
    if !invocation.action.starts_with("analyse.") {
        return Err(ActionError::new(
            422,
            "measurement_not_diagnostics",
            format!(
                "a GTM measurement must be an analyse.* action invocation, not {:?}",
                invocation.action
            ),
        ));
    }
    if let Some(document_id) = input.document_id
        && store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
            .await
            .map_err(|error| crate::documents::document_error(error, action))?
            .is_none()
    {
        return Err(ActionError::resource_not_found("such document"));
    }
    let metric = if input.metric.is_null() {
        json!({})
    } else if input.metric.is_object() {
        input.metric.clone()
    } else {
        return Err(invalid(
            "metric",
            "invalid_type",
            "metric must be a JSON object",
        ));
    };
    let note = input
        .note
        .as_deref()
        .map(str::trim)
        .filter(|note| !note.is_empty());
    if note.is_some_and(|note| note.chars().count() > 2000) {
        return Err(invalid(
            "note",
            "too_long",
            "note must be at most 2000 characters",
        ));
    }
    let record = store::gtm::insert_measurement_tx(
        &mut *tx,
        ctx.tenant,
        &store::gtm::NewGtmMeasurement {
            run_id: run.id,
            campaign_id: input.campaign_id,
            action_invocation_id: invocation.id,
            action: &invocation.action,
            input_hash: &invocation.input_hash,
            document_id: input.document_id,
            metric: &metric,
            note,
            created_by: recorded_actor(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| gtm_error(error, action))?;
    if run.campaign_id.is_none() {
        let attached =
            store::gtm::set_run_campaign_tx(&mut *tx, ctx.tenant, run.id, input.campaign_id)
                .await
                .map_err(|error| store_error(error, action))?;
        if attached.is_none() {
            return Err(ActionError::new(
                409,
                "campaign_mismatch",
                "the GTM run already names a different campaign",
            ));
        }
    }
    Ok(HandlerOutput::created(measurement_out(record)))
}

/// Read one recorded diagnostics measurement.
#[crate::action(
    name = "gtm.measurement_get",
    version = 1,
    kind = "internal",
    scopes = ["processes:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_measurement_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmMeasurementGetIn,
) -> Result<HandlerOutput<GtmMeasurementOut>, ActionError> {
    let action = "gtm.measurement_get";
    let record = store::gtm::get_measurement_tx(&mut *tx, ctx.tenant, input.measurement_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such GTM measurement"))?;
    Ok(HandlerOutput::ok(measurement_out(record)))
}

/// One page of diagnostics measurements, optionally for one run, in recording order.
#[crate::action(
    name = "gtm.measurement_list",
    version = 1,
    kind = "internal",
    scopes = ["processes:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn gtm_measurement_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GtmMeasurementListIn,
) -> Result<Page<GtmMeasurementOut>, ActionError> {
    let action = "gtm.measurement_list";
    let limit = store::actions::clamp_limit(input.limit);
    let cursor = page_cursor(input.cursor.as_deref())?;
    let rows = match input.gtm_run_id {
        Some(run_id) => store::gtm::list_measurements_tx(&mut *tx, ctx.tenant, run_id)
            .await
            .map_err(|error| store_error(error, action))?,
        None => store::gtm::list_all_measurements_tx(&mut *tx, ctx.tenant)
            .await
            .map_err(|error| store_error(error, action))?,
    };
    let mut rows: Vec<_> = rows
        .into_iter()
        .filter(|row| match cursor {
            Some((at, id)) => (row.created_at, row.id) > (at, id),
            None => true,
        })
        .collect();
    let next_cursor = if rows.len() as i64 > limit {
        rows.truncate(limit as usize);
        rows.last()
            .map(|row| store::actions::encode_time_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(Page {
        items: rows.into_iter().map(measurement_out).collect(),
        next_cursor,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_campaign_is_a_422_and_not_a_database_error() {
        use store::campaign::CampaignStoreError as E;
        for (error, code) in [
            (E::Unanchored, "unanchored"),
            (E::NoWorkPackage, "campaign_project_without_work_package"),
        ] {
            let refusal = campaign_store_error(error, "gtm.campaign_create");
            assert_eq!(refusal.status, 422, "{refusal:?}");
            assert_eq!(refusal.errors[0].field, "plan_id", "{refusal:?}");
            assert_eq!(refusal.errors[0].code, code, "{refusal:?}");
        }
    }
}
