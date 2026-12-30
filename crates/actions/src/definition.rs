#![forbid(unsafe_code)]
//! S5.2 — the definition-meeting orchestration (D92, SPEC_V2 §6.9).
//!
//! "The definition meeting — board async, meeting decision." The manager's two orchestration
//! actions live here, under the `project_requests.*` family:
//!
//! * `project_requests.definition_start` — validates the proposed request, selects the expert
//!   panel from the deterministic rule in `seed/definition-panel.json`, resolves the manager's
//!   and each expert's active `job_binding`, schedules the `programme_definition` /
//!   `project_definition` meeting with the manager binding as convener (and chair), invites the
//!   expert bindings and the requesting user, writes the request brief as a governed asset and
//!   an architecture artefact (`cards.assign` requires an architecture artefact), and gives each
//!   expert a contribution card through `cards.create` + the `cards.assign` handoff (binding,
//!   handoff package, bound run, handoff memory).
//! * `project_requests.definition_synthesize` — reads the expert cards' latest runs/draft
//!   documents, drafts (or revises from feedback) the definition as governed assets of the six
//!   definition kinds, writes the WBS draft document (`project-wbs`), collects the output list,
//!   raises the `project_request.definition` approval linked to the request, opens the meeting
//!   and adds the agenda item resolving that approval, and returns the `definition` and
//!   `meeting` surface pointers.
//!
//! No `message`/`message_thread` row is written: experts receive work as cards and report their
//! contribution as the run's result artefact; the meeting positions are the deliberation.
//!
//! The close → approve → promote tail reuses `meetings.close_item`,
//! `project_requests.approve` and `project_requests.promote`; no second decision store exists.

use std::collections::{BTreeSet, HashSet};
use std::str::FromStr;

use conveyor_domain::copilot::SurfaceRef;
use conveyor_domain::memory::{MemoryKind, validate_remember};
use conveyor_domain::{AssetKind, AssetStatus};
use conveyor_domain::{ListKind, TenantId, Version};
use conveyor_store as store;
use conveyor_store::approval::NewApproval;
use conveyor_store::architecture::NewArtifact;
use conveyor_store::card::CardUpdate;
use conveyor_store::document::{DocumentPatch, NewDocument};
use conveyor_store::governance::{AssetPatch, NewAsset};
use conveyor_store::meetings::{
    MeetingActor, NewAgendaItem, NewAttendance, NewMeeting, NewMeetingType,
};
use conveyor_store::project_request::{ProjectRequestRecord, ProjectRequestStoreError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::cards::{
    card_json, card_store_error, cards_create, ensure_card_binding, read_card,
};
use crate::board::events::{CARD_UPDATED, RawEvent, append_raw_event, card_event};
use crate::board::views::CardCreateIn;
use crate::control::approval_error;
use crate::control::run_create::{BoundRun, card_plan_tx, create_bound_run_tx, ensure_andon_tx};
use crate::governance::{invalid, parent_error, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::meetings::meeting_error;
use crate::memory::remember::{MemoryRememberIn, remember_tx};
use crate::memory::source_from_actor;
use crate::spec::{FieldError, HandlerOutput};
use crate::surfaces::SurfaceShowOut;

/// The `approval.kind` and `approval.gate` of the definition approval.
pub const DEFINITION_KIND: &str = "project_request.definition";
/// The meeting type key a programme definition uses.
pub const PROGRAMME_DEFINITION_TYPE: &str = "programme_definition";
/// The meeting type key a project definition uses.
pub const PROJECT_DEFINITION_TYPE: &str = "project_definition";

/// The embedded panel rule and forum policies (`seed/definition-panel.json`).
const DEFINITION_SEED: &str = include_str!("../../../seed/definition-panel.json");

/// The governed-asset kinds a definition may draft (SPEC_V2 §6.9).
const DEFINITION_ASSET_KINDS: [&str; 6] = [
    "programme_brief",
    "charter",
    "blueprint",
    "benefits_strategy",
    "risk_strategy",
    "quality_strategy",
];

// ── seed data ───────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Deserialize)]
struct DefinitionSeed {
    version: u32,
    expert_card_type: String,
    meeting_types: std::collections::BTreeMap<String, MeetingTypeSeed>,
    panel: Vec<PanelRuleSeed>,
}

#[derive(Clone, Debug, Deserialize)]
struct MeetingTypeSeed {
    name: String,
    purpose: String,
    agenda_sources: Value,
    required_participation: Value,
    quorum: i32,
    decision_rule: String,
    evidence_minimum: i32,
    decision_window_seconds: i64,
    timebox_seconds: i64,
    allowed_outcomes: Vec<String>,
    convener_authority: Value,
}

#[derive(Clone, Debug, Deserialize)]
struct PanelRuleSeed {
    role: String,
    #[serde(default)]
    always: bool,
    #[serde(default)]
    min_size: Option<String>,
    #[serde(default)]
    min_complexity: Option<String>,
    #[serde(default)]
    scopes: Vec<String>,
    #[serde(default)]
    output_keywords: Vec<String>,
}

fn load_seed() -> Result<DefinitionSeed, ActionError> {
    let seed: DefinitionSeed = serde_json::from_str(DEFINITION_SEED).map_err(|error| {
        tracing::error!(%error, "the embedded definition seed does not parse");
        ActionError::internal()
    })?;
    if seed.version != 1 {
        tracing::error!(
            version = seed.version,
            "unsupported definition seed version"
        );
        return Err(ActionError::internal());
    }
    Ok(seed)
}

fn size_rank(value: &str) -> Option<u8> {
    match value.trim() {
        "xs" => Some(0),
        "s" => Some(1),
        "m" => Some(2),
        "l" => Some(3),
        "xl" => Some(4),
        _ => None,
    }
}

fn complexity_rank(value: &str) -> Option<u8> {
    match value.trim() {
        "low" => Some(0),
        "moderate" => Some(1),
        "unknown" => Some(2),
        "high" => Some(3),
        _ => None,
    }
}

fn output_text(outputs: &Value) -> String {
    let mut text = String::new();
    if let Some(items) = outputs.as_array() {
        for item in items {
            match item {
                Value::String(raw) => {
                    text.push_str(raw);
                    text.push(' ');
                }
                Value::Object(map) => {
                    for key in ["title", "name", "note"] {
                        if let Some(raw) = map.get(key).and_then(Value::as_str) {
                            text.push_str(raw);
                            text.push(' ');
                        }
                    }
                }
                _ => {}
            }
        }
    }
    text.to_lowercase()
}

/// The deterministic expert panel for a request (SPEC_V2 §6.9, `seed/definition-panel.json`).
fn select_panel(
    seed: &DefinitionSeed,
    record: &ProjectRequestRecord,
    scope_kind: &str,
) -> Vec<String> {
    let outputs = output_text(&record.outputs);
    let size = record.size_estimate.as_deref().and_then(size_rank);
    let complexity = record.complexity.as_deref().and_then(complexity_rank);
    let mut panel = Vec::new();
    for rule in &seed.panel {
        let scope_matches =
            rule.scopes.is_empty() || rule.scopes.iter().any(|s| s.as_str() == scope_kind);
        if !scope_matches {
            continue;
        }
        let size_matches = rule
            .min_size
            .as_deref()
            .and_then(size_rank)
            .is_some_and(|threshold| size.is_some_and(|rank| rank >= threshold));
        let complexity_matches = rule
            .min_complexity
            .as_deref()
            .and_then(complexity_rank)
            .is_some_and(|threshold| complexity.is_some_and(|rank| rank >= threshold));
        let keyword_matches = rule.output_keywords.iter().any(|keyword| {
            let keyword = keyword.trim().to_lowercase();
            !keyword.is_empty() && outputs.contains(keyword.as_str())
        });
        let triggers_declared = rule.min_size.is_some()
            || rule.min_complexity.is_some()
            || !rule.output_keywords.is_empty();
        let selected = rule.always
            || (!triggers_declared || size_matches || complexity_matches || keyword_matches);
        if selected && !panel.iter().any(|role| role == &rule.role) {
            panel.push(rule.role.clone());
        }
    }
    panel
}

// ── error mapping ───────────────────────────────────────────────────────────────────────

fn request_error(error: ProjectRequestStoreError, action: &str) -> ActionError {
    use ProjectRequestStoreError as E;
    match error {
        E::NotFound => ActionError::resource_not_found("project request"),
        E::Promoted { scope, .. } => ActionError::new(
            409,
            "conflict",
            format!("the project request was already promoted to {scope}"),
        ),
        E::Locked { status } => ActionError::new(
            409,
            "conflict",
            format!("the project request is {status} and cannot be changed here"),
        ),
        E::Illegal { from, to } => ActionError::new(
            409,
            "conflict",
            format!("cannot move the project request from {from} to {to}"),
        ),
        E::NotAccepted { status, stage } => ActionError::new(
            409,
            "conflict",
            format!(
                "cannot promote the project request: expected status approved and stage accepted, \
                 got status {status} and stage {stage}"
            ),
        ),
        E::DefinitionPending => ActionError::new(
            409,
            "definition_pending",
            "the project request's definition approval is pending; approve the definition before \
             approving or promoting the request",
        ),
        E::DefinitionNotApproved { status } => ActionError::new(
            409,
            "definition_not_approved",
            format!(
                "the project request's definition approval is {status}, not approved; the \
                 definition must be approved before approving or promoting the request"
            ),
        ),
        E::Stale { current } => ActionError::precondition(format!(
            "{action}: the project request moved to version {current}"
        )),
        E::UnknownStatus(status) => invalid(
            "status",
            "invalid_value",
            format!("{status:?} is not a project request status"),
        ),
        E::Invalid(issues) => ActionError::invalid_input(
            issues
                .into_iter()
                .map(|issue| FieldError {
                    field: issue.field,
                    code: issue.code,
                    detail: issue.detail,
                })
                .collect(),
        ),
        E::Project(error) => ActionError::new(409, "conflict", error.to_string()),
        E::Portfolio(error) => ActionError::new(409, "conflict", error.to_string()),
        E::Deliverable(error) => ActionError::new(409, "conflict", error.to_string()),
        E::Approval(error) => approval_error(error, action),
        E::Database(error) => store_error(error, action),
    }
}

fn governance_error(error: store::governance::GovernanceStoreError, action: &str) -> ActionError {
    use store::governance::GovernanceStoreError as E;
    match error {
        E::NotFound => ActionError::resource_not_found("governed asset"),
        E::VersionMismatch { current } => ActionError::precondition(format!(
            "{action}: the governed asset is at version {}, not the expected version",
            current.get()
        )),
        E::BadCursor => ActionError::internal(),
        E::RequirementTypeRequired | E::RequirementTypeNotAllowed(_) => {
            invalid("requirement_type", "invalid_value", error.to_string())
        }
        E::Illegal(error) => ActionError::new(409, "conflict", error.to_string()),
        E::Vocabulary { what, value } => {
            tracing::error!(what, value = %value, "a stored governed-asset value is outside the domain");
            ActionError::internal()
        }
        E::Parent(error) => parent_error(error, action),
        E::BenefitProfileNotFound => ActionError::resource_not_found("benefit profile"),
        E::ProgrammeMismatch => ActionError::new(
            422,
            "programme_mismatch",
            "the benefit profile belongs to a different programme than the plan's project",
        ),
        E::BindingExists => ActionError::new(
            409,
            "conflict",
            "the plan is already bound to this benefit profile",
        ),
        E::BindingNotFound => ActionError::resource_not_found("benefit binding"),
        E::Database(error) => store_error(error, action),
    }
}

fn document_error(error: store::document::DocumentStoreError, action: &str) -> ActionError {
    use store::document::DocumentStoreError as E;
    match error {
        E::NotFound => ActionError::resource_not_found("document"),
        E::VersionMismatch { current } => ActionError::precondition(format!(
            "{action}: the document is at version {}, not the expected version",
            current.get()
        )),
        E::BadCursor => ActionError::internal(),
        E::Parent(error) => parent_error(error, action),
        E::Database(error) => store_error(error, action),
    }
}

fn architecture_error(
    error: store::architecture::ArchitectureStoreError,
    action: &str,
) -> ActionError {
    use store::architecture::ArchitectureStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        E::NotFound(what) => ActionError::resource_not_found(what),
        E::Stale(what) => ActionError::new(412, "stale", format!("the {what} moved; re-read it")),
        E::Illegal(error) => ActionError::new(409, "conflict", error.to_string()),
        E::Conflict { what, why } => {
            ActionError::new(409, "conflict", format!("the {what}: {why}"))
        }
        E::Meeting(error) => meeting_error(error, action),
    }
}

fn surface_store_error(error: store::surface::SurfaceStoreError, action: &str) -> ActionError {
    use store::surface::SurfaceStoreError as E;
    match error {
        E::Database(error) => store_error(error, action),
        other => {
            tracing::error!(%other, action, "surface store failure");
            ActionError::internal()
        }
    }
}

fn comment_error(error: store::comment::CommentStoreError, action: &str) -> ActionError {
    use store::comment::CommentStoreError as E;
    match error {
        E::Parent(error) => parent_error(error, action),
        E::Database(error) => store_error(error, action),
    }
}

fn actor_user(ctx: &HandlerCtx) -> Option<Uuid> {
    (!ctx.actor_id.is_nil()).then_some(ctx.actor_id)
}

/// The validated pointer for one surface over a subject row — the same checks and constructor
/// `surfaces.show` performs: the surface kind is one of the eight emitters, the subject kind is
/// one of the seven conversation subject kinds, the subject row exists in the tenant, and the
/// pointer comes from [`store::surface::surface_ref`] (never hand-built).
async fn surface_ref_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
    subject_kind: &str,
    subject_id: Uuid,
    action: &str,
) -> Result<SurfaceRef, ActionError> {
    let kind = kind.trim();
    if !crate::surface::SURFACE_KINDS.contains(&kind) {
        tracing::error!(
            kind,
            action,
            "the definition orchestration names an unknown surface kind"
        );
        return Err(ActionError::internal());
    }
    let subject_kind = subject_kind.trim();
    if !store::copilot::is_valid_subject_kind(subject_kind) {
        tracing::error!(
            subject_kind,
            action,
            "the definition orchestration names an unknown subject kind"
        );
        return Err(ActionError::internal());
    }
    let exists = store::surface::subject_exists_tx(&mut *tx, tenant, subject_kind, subject_id)
        .await
        .map_err(|error| surface_store_error(error, action))?;
    if !exists {
        return Err(ActionError::new(
            404,
            "subject_not_found",
            format!("no {subject_kind} {subject_id} exists in this tenant"),
        ));
    }
    store::surface::surface_ref(kind, subject_kind, subject_id).ok_or_else(|| {
        tracing::error!(
            kind,
            subject_kind,
            action,
            "the surface pointer did not validate"
        );
        ActionError::internal()
    })
}

/// The `surfaces.show` output shape of a validated pointer.
fn surface_show_out(surface: SurfaceRef) -> SurfaceShowOut {
    SurfaceShowOut {
        surface_id: surface.surface_id,
        kind: surface.kind,
        subject_kind: surface.subject_kind,
        subject_id: surface.subject_id,
    }
}

// ── inputs and outputs ──────────────────────────────────────────────────────────────────

/// `project_requests.definition_start` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DefinitionStartIn {
    /// The proposed project request.
    pub id: Uuid,
    /// The lane the meeting card (and the expert contribution cards) are born on.
    pub list_id: Uuid,
    /// The lane's board, when the caller wants the board named explicitly (must agree).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board_id: Option<Uuid>,
    /// The manager's job binding, when the caller names it explicitly. Absent resolves the
    /// newest active binding of the manager role (`programme_manager` / `project_manager`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manager_binding_id: Option<Uuid>,
}

/// One expert contribution card and its started bound run.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DefinitionPanelMemberOut {
    /// The expert role key (`seed/definition-panel.json`).
    pub role: String,
    /// The active job binding the card was assigned to.
    pub job_binding_id: Uuid,
    /// The contribution card created for the expert.
    pub card_id: Uuid,
    /// The bound run `cards.assign` started for the card.
    pub run_id: Uuid,
}

/// `project_requests.definition_start` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DefinitionStartOut {
    /// The project request.
    pub request_id: Uuid,
    /// The scheduled definition meeting.
    pub meeting_id: Uuid,
    /// The meeting's card.
    pub meeting_card_id: Uuid,
    /// `programme_definition` or `project_definition`.
    pub meeting_type_key: String,
    /// The manager's job binding (the meeting convener).
    pub manager_binding_id: Uuid,
    /// The request brief's architecture artefact (the `cards.assign` artefact reference).
    pub brief_artifact_id: Uuid,
    /// The request brief's governed asset.
    pub brief_asset_id: Uuid,
    /// The selected expert panel, in card order.
    pub panel: Vec<DefinitionPanelMemberOut>,
}

/// One definition asset the manager supplies to `definition_synthesize`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DefinitionAssetDraftIn {
    /// One of `programme_brief | charter | blueprint | benefits_strategy | risk_strategy |
    /// quality_strategy`.
    pub kind: String,
    /// The asset title; a kind-specific default when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The asset body; a deterministic draft from the request and contributions when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

/// `project_requests.definition_synthesize` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DefinitionSynthesizeIn {
    /// The project request whose definition meeting was started.
    pub id: Uuid,
    /// User/meeting feedback that revises the definition: supersedes the pending definition
    /// approval, defers its agenda item, records the feedback on the meeting card and re-raises.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feedback: Option<String>,
    /// The definition assets to write; when empty the deterministic default set for the scope and
    /// panel is composed.
    #[serde(default)]
    pub assets: Vec<DefinitionAssetDraftIn>,
    /// The WBS draft body; a deterministic draft from the output list when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wbs_draft: Option<String>,
}

/// One definition asset as `definition_synthesize` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DefinitionAssetOut {
    /// The governed asset id.
    pub id: Uuid,
    /// The governed asset kind.
    pub kind: String,
    /// The asset title.
    pub title: String,
    /// `draft | in_review | approved | superseded | archived`.
    pub status: String,
    /// The asset's version.
    pub version: i64,
}

/// One expert contribution card's latest run and draft document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DefinitionContributionOut {
    /// The expert role key.
    pub role: String,
    /// The contribution card.
    pub card_id: Uuid,
    /// The card's latest run, when one started.
    pub run_id: Option<Uuid>,
    /// That run's status.
    pub run_status: Option<String>,
    /// The run's generated draft document, when it wrote one.
    pub document_id: Option<Uuid>,
    /// The draft document's title.
    pub document_title: Option<String>,
    /// True when a run's draft document carries contribution text.
    pub contributed: bool,
}

/// `project_requests.definition_synthesize` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DefinitionSynthesizeOut {
    /// The project request.
    pub request_id: Uuid,
    /// The pending `project_request.definition` approval.
    pub approval_id: Uuid,
    /// The approval's status (normally `pending`).
    pub approval_status: String,
    /// True when the synthesis revised a previous draft from feedback.
    pub revised: bool,
    /// The definition assets written or updated.
    pub assets: Vec<DefinitionAssetOut>,
    /// The WBS draft document (`project-wbs`).
    pub wbs_document_id: Uuid,
    /// The output list the definition commits to.
    pub outputs: Vec<String>,
    /// The expert contribution cards and their latest runs/documents.
    pub contributions: Vec<DefinitionContributionOut>,
    /// The definition meeting.
    pub meeting_id: Uuid,
    /// The agenda item resolving the definition approval.
    pub agenda_item_id: Uuid,
    /// The `definition` surface pointer for the request.
    pub definition_surface: SurfaceShowOut,
    /// The `meeting` surface pointer for the meeting.
    pub meeting_surface: SurfaceShowOut,
}

// ── helpers ─────────────────────────────────────────────────────────────────────────────

fn request_label(record: &ProjectRequestRecord) -> String {
    let from_payload = record
        .payload
        .get("title")
        .and_then(Value::as_str)
        .or_else(|| record.payload.get("name").and_then(Value::as_str))
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if let Some(title) = from_payload {
        return title.to_owned();
    }
    if let Some(objective) = record
        .objective
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return objective.chars().take(80).collect();
    }
    format!("request {}", record.id)
}

fn output_titles(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| match item {
                    Value::String(raw) => {
                        let trimmed = raw.trim();
                        (!trimmed.is_empty()).then(|| trimmed.to_owned())
                    }
                    Value::Object(map) => map
                        .get("title")
                        .or_else(|| map.get("name"))
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .filter(|title| !title.is_empty())
                        .map(str::to_owned),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The definition orchestration precondition: a complete `draft` request at intake stage
/// `proposed` — the same completeness rule `approve` enforces (`missing_for_approval`). A
/// complete draft at any other stage (e.g. `clarifying`) is refused with a stage-specific
/// message naming the stage the definition needs (CD-5.10).
fn ensure_definition_ready(record: &ProjectRequestRecord, action: &str) -> Result<(), ActionError> {
    if record.status != "draft" {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "{action}: the project request is {}; a definition meeting runs on a proposed \
                 draft",
                record.status
            ),
        ));
    }
    let missing = store::project_request::missing_for_approval(record);
    if missing.is_empty() {
        return Ok(());
    }
    let errors: Vec<FieldError> = missing
        .into_iter()
        .map(|field| {
            if field == "stage" {
                FieldError {
                    field: "stage".to_owned(),
                    code: "invalid_value".to_owned(),
                    detail: format!(
                        "{action} requires stage \"proposed\", got {:?}",
                        record.stage
                    ),
                }
            } else {
                FieldError {
                    field: field.to_owned(),
                    code: "required".to_owned(),
                    detail: format!("the definition requires {field}"),
                }
            }
        })
        .collect();
    Err(ActionError::invalid_input(errors))
}

fn request_brief_body(record: &ProjectRequestRecord, scope_kind: &str) -> String {
    let mut body = String::new();
    body.push_str("# Request brief\n\n");
    body.push_str("## Objective\n");
    body.push_str(record.objective.as_deref().unwrap_or(""));
    body.push_str("\n\n## Intake\n");
    body.push_str(&format!(
        "- Scope: {}\n",
        if scope_kind == "programme" {
            "programme"
        } else {
            "project"
        }
    ));
    body.push_str(&format!(
        "- Size estimate: {}\n",
        record.size_estimate.as_deref().unwrap_or("unset")
    ));
    body.push_str(&format!(
        "- Complexity: {}\n",
        record.complexity.as_deref().unwrap_or("unset")
    ));
    body.push_str(&format!(
        "- Autonomy: {}\n",
        record.autonomy.as_deref().unwrap_or("unset")
    ));
    body.push_str("\n## Outputs\n");
    let outputs = output_titles(&record.outputs);
    if outputs.is_empty() {
        body.push_str("_No outputs named._\n");
    } else {
        for output in outputs {
            body.push_str(&format!("- {output}\n"));
        }
    }
    body
}

fn expert_ask(role: &str, record: &ProjectRequestRecord, scope_kind: &str) -> String {
    let outputs = output_titles(&record.outputs);
    format!(
        "Contribute the {role} view to the {scope_kind} definition for request {}.\n\
         Objective: {}\n\
         Size: {}, complexity: {}, autonomy: {}\n\
         Outputs: {}\n\
         Attach your {role} contribution as the card's artefact or a comment; cite the request \
         brief on this card.",
        record.id,
        record.objective.as_deref().unwrap_or(""),
        record.size_estimate.as_deref().unwrap_or("unset"),
        record.complexity.as_deref().unwrap_or("unset"),
        record.autonomy.as_deref().unwrap_or("unset"),
        if outputs.is_empty() {
            "(none named)".to_owned()
        } else {
            outputs.join("; ")
        }
    )
}

fn default_asset_title(kind: &str, label: &str) -> String {
    let prefix = match kind {
        "programme_brief" => "Programme brief",
        "charter" => "Project charter",
        "blueprint" => "Blueprint",
        "benefits_strategy" => "Benefits strategy",
        "risk_strategy" => "Risk strategy",
        "quality_strategy" => "Quality strategy",
        _ => "Definition",
    };
    format!("{prefix}: {label}")
}

fn default_definition_body(
    scope_kind: &str,
    kind: &str,
    record: &ProjectRequestRecord,
    label: &str,
    outputs: &[String],
    contributions: &[store::meetings::DefinitionContributionRecord],
    feedback: Option<&str>,
) -> String {
    let mut body = String::new();
    body.push_str(&format!(
        "# {}: {label}\n\n",
        default_asset_title(kind, label)
    ));
    body.push_str("## Objective\n");
    body.push_str(record.objective.as_deref().unwrap_or(""));
    body.push_str("\n\n## Approach\n");
    let guidance = match kind {
        "programme_brief" => {
            "Outlines the vision, benefit categories, cost/timescale/effort, principal risks and \
             candidate projects."
        }
        "charter" => {
            "Defines the project mandate, objectives, scope, outputs and success measures."
        }
        "blueprint" => "Describes the target architecture and the delivery approach.",
        "benefits_strategy" => {
            "Names the benefit categories, owners, baselines and measurement approach."
        }
        "risk_strategy" => "Names the principal risks, responses and escalation route.",
        "quality_strategy" => "Names the assurance, acceptance and closure approach.",
        _ => "The definition drafted for the meeting.",
    };
    body.push_str(guidance);
    body.push_str("\n\n## Request\n");
    body.push_str(&format!(
        "- Scope: {}\n",
        if scope_kind == "programme" {
            "programme"
        } else {
            "project"
        }
    ));
    body.push_str(&format!(
        "- Size: {}\n",
        record.size_estimate.as_deref().unwrap_or("unset")
    ));
    body.push_str(&format!(
        "- Complexity: {}\n",
        record.complexity.as_deref().unwrap_or("unset")
    ));
    body.push_str(&format!(
        "- Autonomy: {}\n",
        record.autonomy.as_deref().unwrap_or("unset")
    ));
    body.push_str("\n## Outputs\n");
    if outputs.is_empty() {
        body.push_str("_No outputs named._\n");
    } else {
        for output in outputs {
            body.push_str(&format!("- {output}\n"));
        }
    }
    body.push_str("\n## Expert contributions\n");
    if contributions.is_empty() {
        body.push_str("_No expert contribution cards were found._\n");
    } else {
        for contribution in contributions {
            body.push_str(&format!("### {}\n", contribution.role));
            let text = contribution
                .document_body
                .as_deref()
                .map(str::trim)
                .filter(|text| !text.is_empty());
            match text {
                Some(text) => body.push_str(text),
                None => body.push_str(&format!(
                    "No contribution recorded yet (run status: {}).",
                    contribution.run_status.as_deref().unwrap_or("not started")
                )),
            }
            body.push_str("\n\n");
        }
    }
    if let Some(feedback) = feedback {
        body.push_str("## Feedback\n");
        body.push_str(feedback);
        body.push('\n');
    }
    body
}

fn default_wbs_body(label: &str, outputs: &[String]) -> String {
    let mut body = format!("# Work breakdown draft: {label}\n\n## Phases and deliverables\n");
    if outputs.is_empty() {
        body.push_str(&format!("- Definition work: {label}\n"));
    } else {
        for output in outputs {
            body.push_str(&format!("- {output}: deliverable\n"));
        }
    }
    body.push_str(
        "\n## Notes\nA draft for the definition meeting; the WBS is created on the promoted \
         project.\n",
    );
    body
}

fn default_definition_kinds(scope_kind: &str, roles: &HashSet<String>) -> Vec<&'static str> {
    let mut kinds = Vec::new();
    if scope_kind == "programme" {
        kinds.push("programme_brief");
    } else {
        kinds.push("charter");
    }
    if roles.contains("solution_architect") || roles.contains("architect") {
        kinds.push("blueprint");
    }
    if roles.contains("benefits_manager") {
        kinds.push("benefits_strategy");
    }
    if roles.contains("risk_manager") {
        kinds.push("risk_strategy");
    }
    if roles.contains("quality_manager") {
        kinds.push("quality_strategy");
    }
    kinds
}

/// The `cards.assign` handoff written in the caller's transaction: assign the binding, record
/// the handoff package on the card, start the bound run through `create_bound_run_tx` and write
/// the handoff memory row — the same steps `cards.assign` performs, on a card created in the
/// same transaction.
#[allow(clippy::too_many_arguments)]
async fn assign_expert_card_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
    job_binding_id: Uuid,
    note: &str,
    acceptance: Vec<String>,
    artifact_ids: Vec<Uuid>,
    meta: Option<Value>,
) -> Result<Uuid, ActionError> {
    let action = ctx.action;
    ensure_card_binding(&mut *tx, ctx.tenant, job_binding_id).await?;
    let current = read_card(&mut *tx, ctx.tenant, card_id).await?;
    if current.card.archived_at.is_some() {
        return Err(ActionError::new(
            409,
            "card_archived",
            "an archived card cannot be handed off",
        ));
    }
    for artifact_id in &artifact_ids {
        let found = store::architecture::get_artifact_tx(&mut *tx, ctx.tenant, *artifact_id)
            .await
            .map_err(|error| architecture_error(error, action))?;
        if found.is_none() {
            return Err(ActionError::new(
                422,
                "handoff_incomplete",
                format!(
                    "{action}: artifact_ids names {artifact_id}, which is not an artefact in this \
                     tenant"
                ),
            ));
        }
    }
    let kind = MemoryKind::Fact;
    validate_remember(kind, source_from_actor(&ctx.actor_kind), note)
        .map_err(|error| ActionError::new(422, "invalid_input", format!("{action}: {error}")))?;
    let board = store::board::get_board_tx(&mut *tx, ctx.tenant, current.card.board_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("board"))?;
    ensure_andon_tx(
        &mut *tx,
        ctx.tenant,
        board.project_id,
        Some(current.card.id),
        action,
        "created",
    )
    .await?;

    let patch = CardUpdate {
        name: None,
        description: None,
        due_at: None,
        start_at: None,
        due_done: None,
        job_binding_id: Some(job_binding_id),
        feature_id: None,
    };
    let record = store::card::update_card_tx(
        &mut *tx,
        ctx.tenant,
        current.card.id,
        &patch,
        current.card.version,
    )
    .await
    .map_err(|error| card_store_error(error, action))?
    .ok_or_else(|| ActionError::new(412, "precondition-failed", "the card moved; re-read it"))?;

    let mut next_meta = match record.meta.clone() {
        Value::Object(map) => map,
        _ => serde_json::Map::new(),
    };
    next_meta.insert(
        "handoff".to_owned(),
        json!({
            "acceptance": acceptance,
            "artifact_ids": artifact_ids.iter().map(Uuid::to_string).collect::<Vec<_>>(),
        }),
    );
    let next_meta = Value::Object(next_meta);
    let record = store::card::set_card_meta_tx(
        &mut *tx,
        ctx.tenant,
        record.card.id,
        &next_meta,
        record.card.version,
    )
    .await
    .map_err(|error| store_error(error, action))?
    .ok_or_else(|| ActionError::new(412, "precondition-failed", "the card moved; re-read it"))?;
    card_event(
        &mut *tx,
        ctx,
        &record,
        CARD_UPDATED,
        json!({ "card_id": record.card.id, "changed": ["job_binding_id", "meta"] }),
        card_json(&record),
        card_json(&current),
    )
    .await?;

    let (plan, _pinned) = card_plan_tx(&mut *tx, ctx.tenant, record.card.id, action).await?;
    let (run_record, _run) = create_bound_run_tx(
        &mut *tx,
        ctx,
        &record.card,
        BoundRun {
            job_binding_id: Some(job_binding_id),
            correlation_id: None,
            release_hash: None,
            inputs: json!({}),
            scenario_keys: Some(plan),
        },
        action,
    )
    .await?;

    let _memory = remember_tx(
        &mut *tx,
        ctx,
        MemoryRememberIn {
            card_id: record.card.id,
            body: note.to_owned(),
            kind: None,
            source: None,
            run_id: Some(run_record.run.id),
            capability_id: None,
            supersedes_id: None,
            meta,
            client_key: None,
        },
    )
    .await?;

    Ok(run_record.run.id)
}

// ── project_requests.definition_start ───────────────────────────────────────────────────

/// Start the definition meeting for a proposed request: select the expert panel, schedule the
/// `programme_definition` / `project_definition` meeting, invite the expert bindings and the
/// requesting user, write the request brief and give each expert a contribution card with a
/// bound run (board async — D92).
#[crate::action(
    name = "project_requests.definition_start",
    version = 1,
    kind = "internal",
    scopes = ["requests:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn project_requests_definition_start(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DefinitionStartIn,
) -> Result<HandlerOutput<DefinitionStartOut>, ActionError> {
    let action = "project_requests.definition_start";
    let record = store::project_request::lock_project_request_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| request_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("project request"))?;
    if store::project_request::definition_started_for_request_tx(&mut *tx, ctx.tenant, record.id)
        .await
        .map_err(|error| store_error(error, action))?
    {
        return Err(ActionError::new(
            409,
            "definition_already_started",
            format!(
                "a definition has already been started for project request {}; synthesize its \
                 definition instead of starting a second panel",
                record.id
            ),
        ));
    }
    ensure_definition_ready(&record, action)?;

    let scope_kind = record
        .scope_kind
        .as_deref()
        .unwrap_or(store::project_request::DEFAULT_SCOPE_KIND);
    if !store::project_request::SCOPE_KINDS.contains(&scope_kind) {
        return Err(invalid(
            "scope_kind",
            "invalid_value",
            "scope_kind must be programme or project",
        ));
    }
    let (meeting_type_key, manager_role) = if scope_kind == "programme" {
        (PROGRAMME_DEFINITION_TYPE, "programme_manager")
    } else {
        (PROJECT_DEFINITION_TYPE, "project_manager")
    };

    let lane = store::list::get_list_record_tx(&mut *tx, ctx.tenant, input.list_id)
        .await
        .map_err(|error| crate::board::list_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("lane"))?;
    if lane.list.kind == ListKind::Archive {
        return Err(invalid(
            "list_id",
            "invalid_value",
            "a definition meeting is not scheduled on an archive lane",
        ));
    }
    let board_id = lane.list.board_id;
    if let Some(given) = input.board_id
        && given != board_id
    {
        return Err(invalid(
            "board_id",
            "invalid_value",
            "the lane is not on the given board",
        ));
    }

    let seed = load_seed()?;

    let manager_binding = match input.manager_binding_id {
        Some(id) => {
            let binding = store::meetings::role_binding_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| store_error(error, action))?
                .ok_or_else(|| {
                    ActionError::new(
                        422,
                        "not_manager_convener",
                        format!("job binding {id} does not exist in this tenant"),
                    )
                })?;
            if binding.status != "active" {
                return Err(ActionError::new(
                    422,
                    "not_manager_convener",
                    format!(
                        "job binding {id} is {}, not active; only an active manager binding \
                         convenes a definition",
                        binding.status
                    ),
                ));
            }
            if binding.job_key != manager_role {
                return Err(ActionError::new(
                    422,
                    "not_manager_convener",
                    format!(
                        "job binding {id} is job {:?}, not the {manager_role:?} manager of this \
                         {} request",
                        binding.job_key, scope_kind
                    ),
                ));
            }
            if !store::meetings::binding_convenes(&binding.meta, meeting_type_key) {
                return Err(ActionError::new(
                    422,
                    "not_manager_convener",
                    format!(
                        "the manager binding {id} names no convener authority for meeting type \
                         {meeting_type_key:?} (meta.convener_meeting_types)"
                    ),
                ));
            }
            binding.id
        }
        None => {
            let id = store::meetings::active_role_binding_tx(&mut *tx, ctx.tenant, manager_role)
                .await
                .map_err(|error| store_error(error, action))?
                .ok_or_else(|| {
                    ActionError::new(
                        422,
                        "manager_binding_missing",
                        format!(
                            "no active job binding exists for the manager role {manager_role:?}; \
                             wire the manager binding before starting a definition"
                        ),
                    )
                })?;
            let binding = store::meetings::role_binding_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| store_error(error, action))?
                .ok_or_else(ActionError::internal)?;
            if !store::meetings::binding_convenes(&binding.meta, meeting_type_key) {
                return Err(ActionError::new(
                    422,
                    "not_manager_convener",
                    format!(
                        "the manager binding {id} names no convener authority for meeting type \
                         {meeting_type_key:?} (meta.convener_meeting_types)"
                    ),
                ));
            }
            id
        }
    };

    let panel_roles = select_panel(&seed, &record, scope_kind);
    let mut panel: Vec<(String, Uuid)> = Vec::with_capacity(panel_roles.len());
    let mut missing_roles: Vec<String> = Vec::new();
    for role in panel_roles {
        match store::meetings::active_role_binding_tx(&mut *tx, ctx.tenant, &role)
            .await
            .map_err(|error| store_error(error, action))?
        {
            Some(binding_id) => panel.push((role, binding_id)),
            None => missing_roles.push(role),
        }
    }
    if !missing_roles.is_empty() {
        return Err(ActionError::new(
            422,
            "expert_binding_missing",
            format!(
                "no active job binding exists for expert role(s): {}; wire the expert bindings \
                 before starting the definition",
                missing_roles.join(", ")
            ),
        ));
    }

    let existing_type =
        store::meetings::latest_meeting_type_tx(&mut *tx, ctx.tenant, meeting_type_key)
            .await
            .map_err(|error| meeting_error(error, action))?;
    let policy_seed: Option<&MeetingTypeSeed> = if existing_type.is_some() {
        None
    } else {
        Some(seed.meeting_types.get(meeting_type_key).ok_or_else(|| {
            tracing::error!(%meeting_type_key, "no definition meeting policy in the seed");
            ActionError::internal()
        })?)
    };
    let new_policy = policy_seed.map(|policy| NewMeetingType {
        key: meeting_type_key,
        name: policy.name.as_str(),
        purpose: policy.purpose.as_str(),
        agenda_sources: &policy.agenda_sources,
        required_participation: &policy.required_participation,
        quorum: policy.quorum,
        decision_rule: policy.decision_rule.as_str(),
        evidence_minimum: policy.evidence_minimum,
        decision_window_seconds: policy.decision_window_seconds,
        timebox_seconds: policy.timebox_seconds,
        allowed_outcomes: policy.allowed_outcomes.as_slice(),
        convener_authority: &policy.convener_authority,
    });

    let label = request_label(&record);
    let scope_label = if scope_kind == "programme" {
        "Programme"
    } else {
        "Project"
    };
    let title = format!("{scope_label} definition: {label}");
    let description = format!(
        "Definition meeting for project request {}: {}. Size {}, complexity {}, autonomy {}.",
        record.id,
        record.objective.as_deref().unwrap_or(""),
        record.size_estimate.as_deref().unwrap_or("unset"),
        record.complexity.as_deref().unwrap_or("unset"),
        record.autonomy.as_deref().unwrap_or("unset")
    );
    let actor = MeetingActor {
        id: ctx.actor_id,
        role: ctx.role.as_str(),
    };
    let meeting = store::meetings::schedule_tx(
        &mut *tx,
        ctx.tenant,
        actor,
        &NewMeeting {
            meeting_type_key,
            policy: new_policy.as_ref(),
            title: &title,
            description: &description,
            list_id: input.list_id,
            board_id: Some(board_id),
            convener_kind: "job_binding",
            convener_id: manager_binding,
            cadence_slot: None,
        },
    )
    .await
    .map_err(|error| meeting_error(error, action))?;

    // The request brief: a governed asset (visible on the definition surface) and an
    // architecture artefact (`cards.assign` requires an architecture-artifact id pre-promotion,
    // when the request has no project row yet).
    let brief_kind = if scope_kind == "programme" {
        AssetKind::ProgrammeBrief
    } else {
        AssetKind::Charter
    };
    let brief_title = format!("Request brief: {label}");
    let brief_body = request_brief_body(&record, scope_kind);
    let brief_asset = store::governance::insert_asset_tx(
        &mut *tx,
        ctx.tenant,
        &NewAsset {
            kind: brief_kind,
            key: format!("brief-{}", record.id.simple()),
            title: brief_title.clone(),
            body: brief_body.clone(),
            project_id: record.project_id,
            owner_user_id: None,
            phase_code: None,
            acceptance: json!([]),
            links: json!({ "project_request_id": record.id.to_string() }),
            lens: json!({}),
            meta: json!({
                "role": "request_brief",
                "project_request_id": record.id.to_string(),
                "definition_meeting_id": meeting.id.to_string(),
                "source": action,
            }),
            requirement_type: None,
            author_id: actor_user(&ctx),
        },
    )
    .await
    .map_err(|error| governance_error(error, action))?;
    let no_entries: &[store::architecture::NewEntry] = &[];
    let brief_artifact = store::architecture::create_artifact_tx(
        &mut *tx,
        ctx.tenant,
        &NewArtifact {
            project_id: None,
            artifact_type_id: None,
            phase_code: "preliminary".to_owned(),
            plateau: "psa".to_owned(),
            artifact_kind: "catalog".to_owned(),
            title: brief_title,
            change_initiative: None,
            purpose: record.objective.clone(),
            stakeholders: None,
            scope: Some(format!("project_request:{}", record.id)),
            document_id: None,
            contract_id: None,
            meta: Some(json!({
                "role": "definition_brief",
                "project_request_id": record.id.to_string(),
                "brief_asset_id": brief_asset.id.to_string(),
                "meeting_id": meeting.id.to_string(),
                "manager_binding_id": manager_binding.to_string(),
                "objective": record.objective,
                "size_estimate": record.size_estimate,
                "complexity": record.complexity,
                "autonomy": record.autonomy,
                "outputs": record.outputs,
                "brief_asset_body": brief_body,
            })),
            author_id: actor_user(&ctx),
        },
        no_entries,
    )
    .await
    .map_err(|error| architecture_error(error, action))?;

    // Attendees: the manager (chair), every expert binding (member), the requesting user (member).
    store::meetings::invite_tx(
        &mut *tx,
        ctx.tenant,
        meeting.id,
        &NewAttendance {
            participant_kind: "job_binding",
            participant_id: manager_binding,
            seat: "chair",
            department_id: None,
            delegated_from: None,
        },
    )
    .await
    .map_err(|error| meeting_error(error, action))?;
    for (_, binding_id) in &panel {
        if *binding_id == manager_binding {
            continue;
        }
        store::meetings::invite_tx(
            &mut *tx,
            ctx.tenant,
            meeting.id,
            &NewAttendance {
                participant_kind: "job_binding",
                participant_id: *binding_id,
                seat: "member",
                department_id: None,
                delegated_from: None,
            },
        )
        .await
        .map_err(|error| meeting_error(error, action))?;
    }
    let requester = record
        .requested_by
        .or_else(|| (ctx.actor_kind == "user").then_some(ctx.actor_id));
    if let Some(user_id) = requester {
        store::meetings::invite_tx(
            &mut *tx,
            ctx.tenant,
            meeting.id,
            &NewAttendance {
                participant_kind: "app_user",
                participant_id: user_id,
                seat: "member",
                department_id: None,
                delegated_from: None,
            },
        )
        .await
        .map_err(|error| meeting_error(error, action))?;
    }

    // One contribution card per expert, handed off through the cards.assign semantics.
    let mut members: Vec<DefinitionPanelMemberOut> = Vec::with_capacity(panel.len());
    for (role, binding_id) in &panel {
        let note = expert_ask(role, &record, scope_kind);
        let created = cards_create(
            &mut *tx,
            ctx.clone(),
            CardCreateIn {
                board_id,
                list_id: input.list_id,
                name: format!("Definition contribution: {role} — {label}"),
                description: Some(note.clone()),
                card_type_code: seed.expert_card_type.clone(),
                due_at: None,
                start_at: None,
                parent_card_id: None,
                job_binding_id: None,
                feature_id: None,
                meta: Some(json!({
                    "definition_role": role,
                    "project_request_id": record.id.to_string(),
                    "definition_meeting_id": meeting.id.to_string(),
                    "brief_artifact_id": brief_artifact.id.to_string(),
                })),
                trace_link: None,
                internal_coach_card: false,
                internal_system_card: false,
            },
        )
        .await?
        .value;
        let card_id = Uuid::parse_str(&created.id).map_err(|error| {
            tracing::error!(%error, "cards.create returned a non-uuid card id");
            ActionError::internal()
        })?;
        let run_id = assign_expert_card_tx(
            &mut *tx,
            &ctx,
            card_id,
            *binding_id,
            &note,
            vec![
                format!(
                    "A contribution artefact or comment stating the {role} view for this definition"
                ),
                "It addresses the request brief and the named outputs".to_owned(),
            ],
            vec![brief_artifact.id],
            Some(json!({
                "definition_role": role,
                "project_request_id": record.id.to_string(),
                "brief_artifact_id": brief_artifact.id.to_string(),
            })),
        )
        .await?;
        members.push(DefinitionPanelMemberOut {
            role: role.clone(),
            job_binding_id: *binding_id,
            card_id,
            run_id,
        });
    }

    let out = DefinitionStartOut {
        request_id: record.id,
        meeting_id: meeting.id,
        meeting_card_id: meeting.card_id,
        meeting_type_key: meeting_type_key.to_owned(),
        manager_binding_id: manager_binding,
        brief_artifact_id: brief_artifact.id,
        brief_asset_id: brief_asset.id,
        panel: members,
    };
    let data = serde_json::to_value(&out).unwrap_or(Value::Null);
    append_raw_event(
        &mut *tx,
        &ctx,
        &RawEvent {
            topic: format!("project_request:{}", record.id),
            board_id: None,
            aggregate_type: "project_request",
            aggregate_id: record.id,
            event_type: "project_request.definition_started",
            payload: json!({
                "request_id": record.id,
                "meeting_id": out.meeting_id,
                "meeting_card_id": out.meeting_card_id,
                "meeting_type_key": out.meeting_type_key,
                "manager_binding_id": out.manager_binding_id,
                "brief_artifact_id": out.brief_artifact_id,
                "brief_asset_id": out.brief_asset_id,
                "panel": out.panel.iter().map(|member| json!({
                    "role": member.role,
                    "job_binding_id": member.job_binding_id,
                    "card_id": member.card_id,
                    "run_id": member.run_id,
                })).collect::<Vec<_>>(),
            }),
            data,
            prev_data: Value::Null,
        },
    )
    .await?;

    Ok(HandlerOutput::created(out))
}

// ── project_requests.definition_synthesize ──────────────────────────────────────────────

/// Synthesize the definition from the experts' contributions: draft the definition assets and
/// the WBS draft document, raise the `project_request.definition` approval linked to the request,
/// open the meeting and add the agenda item resolving that approval. With `feedback`, revise:
/// void the pending approval, defer its agenda item, record the feedback on the meeting card and
/// re-raise.
#[crate::action(
    name = "project_requests.definition_synthesize",
    version = 1,
    kind = "internal",
    scopes = ["requests:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn project_requests_definition_synthesize(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: DefinitionSynthesizeIn,
) -> Result<HandlerOutput<DefinitionSynthesizeOut>, ActionError> {
    let action = "project_requests.definition_synthesize";
    let record = store::project_request::lock_project_request_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| request_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("project request"))?;
    ensure_definition_ready(&record, action)?;
    let scope_kind = record
        .scope_kind
        .as_deref()
        .unwrap_or(store::project_request::DEFAULT_SCOPE_KIND);
    let labels = if scope_kind == "programme" {
        ("programme", "Programme")
    } else {
        ("project", "Project")
    };
    let (scope_lower, scope_label) = labels;

    let brief = store::meetings::definition_brief_tx(&mut *tx, ctx.tenant, record.id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "definition_not_started",
                "no definition meeting has been started for this request; call \
                 project_requests.definition_start first",
            )
        })?;
    let meeting_id = brief
        .meta
        .get("meeting_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| {
            tracing::error!(request = %record.id, "the definition brief names no meeting_id");
            ActionError::internal()
        })?;

    let contributions =
        store::meetings::definition_contributions_tx(&mut *tx, ctx.tenant, record.id, meeting_id)
            .await
            .map_err(|error| store_error(error, action))?;
    let feedback = input
        .feedback
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty());
    let latest =
        store::project_request::latest_definition_approval_tx(&mut *tx, ctx.tenant, record.id)
            .await
            .map_err(|error| store_error(error, action))?;
    // The latest definition approval decides whether this call is a first synthesis, a revision
    // superseding a pending approval, or a refusal: a decided definition is never reopened
    // without feedback; an approved definition is final and cannot be revised at all.
    let (pending, revised) = match latest {
        Some((old_id, status)) if status == "pending" => {
            if feedback.is_none() {
                return Err(ActionError::new(
                    409,
                    "definition_approval_pending",
                    format!(
                        "the definition approval {old_id} is already pending; supply feedback to \
                         revise the definition"
                    ),
                ));
            }
            (Some(old_id), true)
        }
        Some((old_id, status)) => {
            if feedback.is_none() {
                return Err(ActionError::new(
                    409,
                    "definition_already_decided",
                    format!(
                        "the definition approval {old_id} is already {status}; a decided \
                         definition cannot be re-synthesized without addressing the decision"
                    ),
                ));
            }
            if status == "approved" {
                return Err(ActionError::new(
                    409,
                    "definition_already_approved",
                    format!(
                        "the definition approval {old_id} is already approved; an approved \
                         definition is final and cannot be revised"
                    ),
                ));
            }
            (None, true)
        }
        None => (None, false),
    };

    let mut meeting = store::meetings::get_meeting_tx(&mut *tx, ctx.tenant, meeting_id)
        .await
        .map_err(|error| meeting_error(error, action))?
        .ok_or_else(|| {
            tracing::error!(%meeting_id, "the definition meeting vanished");
            ActionError::internal()
        })?;
    if meeting.status == "scheduled" {
        meeting = store::meetings::open_tx(&mut *tx, ctx.tenant, meeting_id, None)
            .await
            .map_err(|error| meeting_error(error, action))?;
    } else if meeting.status != "live" {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "the definition meeting is {} and takes no definition item",
                meeting.status
            ),
        ));
    }

    if let Some(old_id) = pending {
        let items = store::meetings::list_agenda_tx(&mut *tx, ctx.tenant, meeting_id)
            .await
            .map_err(|error| meeting_error(error, action))?;
        if let Some(item) = items.iter().find(|item| {
            item.resolved_kind == "approval" && item.resolved_id == old_id && item.outcome.is_none()
        }) {
            store::meetings::defer_agenda_item_tx(
                &mut *tx,
                ctx.tenant,
                meeting_id,
                item.id,
                "superseded by revised definition",
            )
            .await
            .map_err(|error| meeting_error(error, action))?;
        }
        let voided =
            store::surface::void_pending_definition_approval_tx(&mut *tx, ctx.tenant, record.id)
                .await
                .map_err(|error| surface_store_error(error, action))?;
        if voided != Some(old_id) {
            return Err(ActionError::new(
                409,
                "conflict",
                "the pending definition approval could not be voided",
            ));
        }
        // The approval's own aggregate topic and `approval.voided` type (the shape
        // `runs.cancel` writes): a canvas subscribed to `approval:{id}` refreshes when the
        // revised definition supersedes the pending gate.
        append_raw_event(
            &mut *tx,
            &ctx,
            &RawEvent {
                topic: format!("approval:{old_id}"),
                board_id: None,
                aggregate_type: "approval",
                aggregate_id: old_id,
                event_type: "approval.voided",
                payload: json!({
                    "approval_id": old_id,
                    "run_id": Value::Null,
                }),
                data: Value::Null,
                prev_data: Value::Null,
            },
        )
        .await?;
    }
    if let Some(feedback) = feedback {
        store::comment::insert_comment_tx(
            &mut *tx,
            ctx.tenant,
            &store::comment::NewComment {
                card_id: meeting.card_id,
                author_id: actor_user(&ctx),
                body: format!("Definition feedback: {feedback}"),
            },
        )
        .await
        .map_err(|error| comment_error(error, action))?;
    }

    let label = request_label(&record);
    let outputs = output_titles(&record.outputs);
    let contribution_roles: HashSet<String> =
        contributions.iter().map(|row| row.role.clone()).collect();

    let mut drafts: Vec<(AssetKind, String, String)> = Vec::new();
    if input.assets.is_empty() {
        for kind in default_definition_kinds(scope_lower, &contribution_roles) {
            let asset_kind = AssetKind::from_str(kind).map_err(|error| {
                tracing::error!(%kind, %error, "a default definition kind does not parse");
                ActionError::internal()
            })?;
            drafts.push((
                asset_kind,
                default_asset_title(kind, &label),
                default_definition_body(
                    scope_lower,
                    kind,
                    &record,
                    &label,
                    &outputs,
                    &contributions,
                    feedback,
                ),
            ));
        }
    } else {
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for draft in &input.assets {
            let kind_raw = draft.kind.trim();
            if !DEFINITION_ASSET_KINDS.contains(&kind_raw) {
                return Err(invalid(
                    "assets",
                    "invalid_value",
                    format!(
                        "{kind_raw:?} is not a definition asset kind; expected one of {}",
                        DEFINITION_ASSET_KINDS.join(", ")
                    ),
                ));
            }
            if !seen.insert(kind_raw.to_owned()) {
                return Err(invalid(
                    "assets",
                    "invalid_value",
                    format!("{kind_raw:?} is named more than once"),
                ));
            }
            let asset_kind = AssetKind::from_str(kind_raw)
                .map_err(|error| invalid("assets", "invalid_value", error.to_string()))?;
            let title = draft
                .title
                .as_deref()
                .map(str::trim)
                .filter(|title| !title.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| default_asset_title(kind_raw, &label));
            let body = draft
                .body
                .as_deref()
                .map(str::trim)
                .filter(|body| !body.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    default_definition_body(
                        scope_lower,
                        kind_raw,
                        &record,
                        &label,
                        &outputs,
                        &contributions,
                        feedback,
                    )
                });
            drafts.push((asset_kind, title, body));
        }
    }

    let mut assets_out: Vec<DefinitionAssetOut> = Vec::with_capacity(drafts.len());
    let mut kept_kinds: Vec<String> = Vec::with_capacity(drafts.len());
    for (kind, title, body) in drafts {
        let kind_str = kind.as_str();
        kept_kinds.push(kind_str.to_owned());
        let mut meta_map = serde_json::Map::new();
        meta_map.insert("role".to_owned(), json!("definition_asset"));
        meta_map.insert(
            "project_request_id".to_owned(),
            json!(record.id.to_string()),
        );
        meta_map.insert("source".to_owned(), json!(action));
        meta_map.insert("revised".to_owned(), json!(revised));
        if let Some(feedback) = feedback {
            meta_map.insert("feedback".to_owned(), json!(feedback));
        }
        let existing =
            store::meetings::definition_asset_id_tx(&mut *tx, ctx.tenant, record.id, kind_str)
                .await
                .map_err(|error| store_error(error, action))?;
        if let Some(asset_id) = existing {
            let current = store::governance::get_asset_record_tx(&mut *tx, ctx.tenant, asset_id)
                .await
                .map_err(|error| governance_error(error, action))?
                .ok_or_else(ActionError::internal)?;
            let mut next_meta = match current.meta.clone() {
                Value::Object(map) => map,
                _ => serde_json::Map::new(),
            };
            for (key, value) in &meta_map {
                next_meta.insert(key.clone(), value.clone());
            }
            let updated = store::governance::update_asset_tx(
                &mut *tx,
                ctx.tenant,
                asset_id,
                current.version,
                &AssetPatch {
                    key: None,
                    title: Some(title),
                    body: Some(body),
                    project_id: None,
                    owner_user_id: None,
                    phase_code: None,
                    acceptance: None,
                    links: None,
                    lens: None,
                    meta: Some(Value::Object(next_meta)),
                    requirement_type: None,
                },
                actor_user(&ctx),
            )
            .await
            .map_err(|error| governance_error(error, action))?;
            assets_out.push(DefinitionAssetOut {
                id: updated.id,
                kind: updated.kind.as_str().to_owned(),
                title: updated.title,
                status: updated.status.as_str().to_owned(),
                version: i64::try_from(updated.version.get()).unwrap_or(i64::MAX),
            });
        } else {
            let inserted = store::governance::insert_asset_tx(
                &mut *tx,
                ctx.tenant,
                &NewAsset {
                    kind,
                    key: format!("definition-{}-{}", kind_str, record.id.simple()),
                    title,
                    body,
                    project_id: record.project_id,
                    owner_user_id: None,
                    phase_code: None,
                    acceptance: json!([]),
                    links: json!({ "project_request_id": record.id.to_string() }),
                    lens: json!({}),
                    meta: Value::Object(meta_map),
                    requirement_type: None,
                    author_id: actor_user(&ctx),
                },
            )
            .await
            .map_err(|error| governance_error(error, action))?;
            assets_out.push(DefinitionAssetOut {
                id: inserted.id,
                kind: inserted.kind.as_str().to_owned(),
                title: inserted.title,
                status: inserted.status.as_str().to_owned(),
                version: i64::try_from(inserted.version.get()).unwrap_or(i64::MAX),
            });
        }
    }

    // A revision with an explicit asset list may drop a previously drafted kind; archive the
    // dropped definition assets so they are no longer linked to the definition.
    let dropped_assets = store::meetings::definition_asset_ids_except_tx(
        &mut *tx,
        ctx.tenant,
        record.id,
        &kept_kinds,
    )
    .await
    .map_err(|error| store_error(error, action))?;
    for asset_id in dropped_assets {
        store::governance::transition_asset_tx(
            &mut *tx,
            ctx.tenant,
            asset_id,
            AssetStatus::Archived,
            actor_user(&ctx),
        )
        .await
        .map_err(|error| governance_error(error, action))?;
    }

    let wbs_title = format!("WBS draft: {label}");
    let wbs_body = input
        .wbs_draft
        .as_deref()
        .map(str::trim)
        .filter(|body| !body.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| default_wbs_body(&label, &outputs));
    let mut wbs_meta_map = serde_json::Map::new();
    wbs_meta_map.insert("role".to_owned(), json!("wbs_draft"));
    wbs_meta_map.insert(
        "project_request_id".to_owned(),
        json!(record.id.to_string()),
    );
    wbs_meta_map.insert("source".to_owned(), json!(action));
    wbs_meta_map.insert("revised".to_owned(), json!(revised));
    if let Some(feedback) = feedback {
        wbs_meta_map.insert("feedback".to_owned(), json!(feedback));
    }
    let wbs_meta = Value::Object(wbs_meta_map);
    let wbs_hash = crate::spec::sha256_hex(wbs_body.as_bytes());
    let wbs_document_id =
        match store::meetings::definition_wbs_document_tx(&mut *tx, ctx.tenant, record.id)
            .await
            .map_err(|error| store_error(error, action))?
        {
            Some((document_id, version)) => {
                let expected =
                    Version::new(u64::try_from(version).unwrap_or(1)).unwrap_or(Version::INITIAL);
                let updated = store::document::update_document_tx(
                    &mut *tx,
                    ctx.tenant,
                    document_id,
                    expected,
                    &DocumentPatch {
                        title: Some(wbs_title.clone()),
                        meta: Some(wbs_meta),
                        body: Some(wbs_body),
                        content_hash: Some(wbs_hash),
                        card_id: None,
                        publishable: None,
                        category: Some("project-wbs".to_owned()),
                        unit: None,
                        status: None,
                        updated_by: actor_user(&ctx),
                    },
                )
                .await
                .map_err(|error| document_error(error, action))?;
                updated.id
            }
            None => {
                let created = store::document::create_document_tx(
                    &mut *tx,
                    ctx.tenant,
                    &NewDocument {
                        id: Uuid::now_v7(),
                        project_id: record.project_id,
                        card_id: None,
                        parent_document_id: None,
                        kind: "document".to_owned(),
                        title: wbs_title.clone(),
                        status: "active".to_owned(),
                        object_key: None,
                        content_hash: Some(wbs_hash),
                        body: Some(wbs_body),
                        external_ref: None,
                        meta: wbs_meta,
                        publishable: false,
                        category: Some("project-wbs".to_owned()),
                        unit: None,
                        created_by: actor_user(&ctx),
                        updated_by: actor_user(&ctx),
                    },
                )
                .await
                .map_err(|error| document_error(error, action))?;
                created.id
            }
        };

    let mut evidence: Vec<Value> = assets_out
        .iter()
        .map(|asset| {
            json!({
                "kind": "governed_asset",
                "id": asset.id.to_string(),
                "title": asset.title,
            })
        })
        .collect();
    evidence.push(json!({
        "kind": "document",
        "id": wbs_document_id.to_string(),
        "title": wbs_title,
    }));
    evidence.push(json!({
        "kind": "architecture_artifact",
        "id": brief.artifact_id.to_string(),
        "title": "Request brief",
    }));

    let approval_description = format!("Approve the {scope_label} definition: {label}");
    let mut approval_meta = serde_json::Map::new();
    approval_meta.insert(
        "project_request_id".to_owned(),
        json!(record.id.to_string()),
    );
    approval_meta.insert("description".to_owned(), json!(approval_description));
    approval_meta.insert(
        "target".to_owned(),
        json!(format!("project_request:{}", record.id)),
    );
    approval_meta.insert("evidence".to_owned(), Value::Array(evidence.clone()));
    approval_meta.insert(
        "assets".to_owned(),
        json!(
            assets_out
                .iter()
                .map(|asset| json!({
                    "id": asset.id.to_string(),
                    "kind": asset.kind,
                    "title": asset.title,
                }))
                .collect::<Vec<_>>()
        ),
    );
    approval_meta.insert(
        "wbs_document_id".to_owned(),
        json!(wbs_document_id.to_string()),
    );
    approval_meta.insert("outputs".to_owned(), json!(outputs));
    approval_meta.insert("meeting_id".to_owned(), json!(meeting_id.to_string()));
    approval_meta.insert("revised".to_owned(), json!(revised));
    if let Some(feedback) = feedback {
        approval_meta.insert("feedback".to_owned(), json!(feedback));
    }
    let mut new_approval = NewApproval::new(DEFINITION_KIND, DEFINITION_KIND);
    new_approval.card_id = Some(meeting.card_id);
    new_approval.project_id = record.project_id;
    new_approval.required_decisions = 1;
    new_approval.requested_by = actor_user(&ctx);
    new_approval.meta = Value::Object(approval_meta);
    let approval = store::approval::insert_approval_tx(&mut *tx, ctx.tenant, &new_approval)
        .await
        .map_err(|error| approval_error(error, action))?;

    let evidence_refs = Value::Array(evidence);
    let no_departments: &[Uuid] = &[];
    let agenda_item = store::meetings::agenda_add_tx(
        &mut *tx,
        ctx.tenant,
        meeting_id,
        &NewAgendaItem {
            resolved_kind: "approval",
            resolved_id: approval.id,
            participating_departments: no_departments,
            evidence_refs: &evidence_refs,
        },
    )
    .await
    .map_err(|error| meeting_error(error, action))?;

    let contribution_out: Vec<DefinitionContributionOut> = contributions
        .iter()
        .map(|row| DefinitionContributionOut {
            role: row.role.clone(),
            card_id: row.card_id,
            run_id: row.run_id,
            run_status: row.run_status.clone(),
            document_id: row.document_id,
            document_title: row.document_title.clone(),
            contributed: row
                .document_body
                .as_deref()
                .is_some_and(|body| !body.trim().is_empty()),
        })
        .collect();
    let definition_surface = surface_show_out(
        surface_ref_tx(
            &mut *tx,
            ctx.tenant,
            "definition",
            "project_request",
            record.id,
            action,
        )
        .await?,
    );
    let meeting_surface = surface_show_out(
        surface_ref_tx(
            &mut *tx, ctx.tenant, "meeting", "meeting", meeting_id, action,
        )
        .await?,
    );
    let out = DefinitionSynthesizeOut {
        request_id: record.id,
        approval_id: approval.id,
        approval_status: approval.status.to_string(),
        revised,
        assets: assets_out.clone(),
        wbs_document_id,
        outputs: outputs.clone(),
        contributions: contribution_out,
        meeting_id,
        agenda_item_id: agenda_item.id,
        definition_surface,
        meeting_surface,
    };
    let event_type = if revised {
        "project_request.definition_revised"
    } else {
        "project_request.definition_proposed"
    };
    let data = serde_json::to_value(&out).unwrap_or(Value::Null);
    append_raw_event(
        &mut *tx,
        &ctx,
        &RawEvent {
            topic: format!("project_request:{}", record.id),
            board_id: None,
            aggregate_type: "project_request",
            aggregate_id: record.id,
            event_type,
            payload: json!({
                "request_id": record.id,
                "approval_id": approval.id,
                "meeting_id": meeting_id,
                "agenda_item_id": agenda_item.id,
                "revised": revised,
                "assets": assets_out.iter().map(|asset| json!({
                    "id": asset.id.to_string(),
                    "kind": asset.kind,
                    "title": asset.title,
                })).collect::<Vec<_>>(),
                "wbs_document_id": wbs_document_id,
                "outputs": outputs,
            }),
            data,
            prev_data: Value::Null,
        },
    )
    .await?;

    Ok(HandlerOutput::created(out))
}
