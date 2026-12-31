//! `project_request` — the CP→conveyor intake (S07, data-arch §2.7; D91 intake lifecycle).
//!
//! The bridge writes a `draft`; a human approves or rejects it; `promote` creates the project
//! **or programme** in the same transaction — the project through
//! [`crate::project::insert_project_tx`], the programme through
//! [`crate::portfolio::create_programme_tx`] — never by re-calling `projects.create` or
//! `programmes.create`. Idempotency is `uq (tenant_id, external_ref)`.
//!
//! **Re-posting an existing `external_ref`** updates the payload in place when the row is
//! `draft` or `rejected` (a rejected row re-opens as `draft`), and is refused when the row
//! has moved past that: `promoted` is [`ProjectRequestStoreError::Promoted`] carrying the
//! project id, because S07 §5.4's contract makes that a `409` with the created project.
//! `approved` cannot be re-opened either, and is [`ProjectRequestStoreError::Locked`].
//!
//! **Intake lifecycle (migration 0224, D91).** `status` keeps its idempotent lifecycle
//! (`draft|approved|rejected|promoted|expired`); `stage` is the separate intake phase
//! (`opened → clarifying → scoping → proposed → accepted|declined`). `approve` requires
//! `status` in `draft|rejected` **and** a non-blank objective, non-empty outputs, size,
//! complexity and autonomy set, at `stage = 'proposed'`; it sets `status='approved'` and
//! `stage='accepted'`. `reject` sets `status='rejected'` and `stage='declined'`. `promote`
//! requires approved/accepted and creates the target named by `scope_kind` (NULL defaults to
//! `project` for backward compatibility), stamps `scope_kind`/`scope_id` (and `project_id`
//! for a project), writes the target's `autonomy_ceiling`, and turns a project's `outputs`
//! into `project_deliverable` rows; a programme's outputs stay on the request. `scope_kind`
//! is the requested/promoted target kind (settable before promotion, without a `scope_id`);
//! `scope_id` is output-only and stamped by `promote` — a caller-supplied `scope_id` on
//! create/update is refused with a typed 422 on `scope_id`.
//!
//! **Outputs shape.** `outputs` is a JSON array of `{ "title": "<non-blank>", "note": "…" }`
//! objects (the canonical stored shape). Intake may send plain strings, `{title, note}`
//! objects, or the surface's `{name, selected}` rows; [`normalize_outputs`] normalises them
//! and refuses blank or duplicate titles with a typed 422.
//!
//! **Clarification is an approval** (§6.6 rule 3): [`open_project_request_clarification_tx`]
//! opens a `kind='project_request.clarify'` approval whose `meta` carries
//! `requires_answer: true`, `project_request_id` and the `missing_fields` it names. The answer
//! is the approval decision's note / `item_decisions`; [`apply_project_request_clarification_tx`]
//! applies that answer to the request. `approval.kind` is free text (0002), so no migration is
//! needed for the kind.
//!
//! Status changes are status-guarded, not version-guarded (CONTRACT §3); an edit is
//! version-guarded through `expected_version` (the caller's `If-Match`).
//!
//! **Expiry.** [`expire_stale_project_requests_tx`] moves a `draft` still unresolved after
//! [`TIMEOUT_HOURS`] to the terminal `expired` status in place (S06 §5.3's
//! `project_request.timeout`, S07 §5.4). The row is never deleted; the `version` bump makes the
//! expiry visible to every reader, and a second sweep matches no row.

use chrono::{DateTime, Utc};
use conveyor_domain::{Approval, TenantId, Version};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::approval::{ApprovalStoreError, NewApproval, get_approval_tx, insert_approval_tx};
use crate::parent::{Parent, ParentError, ensure_optional_parent_tx};
use crate::portfolio::{NewProgrammeRow, PortfolioStoreError, create_programme_tx};
use crate::project::{NewProject, ProjectStoreError, insert_project_tx};
use crate::project_deliverable::{
    DeliverableStoreError, MAX_PER_PROJECT, NewDeliverable, insert_deliverable_tx,
};
use crate::version_of;

/// The five `project_request.status` values (0007's CHECK, widened by 0106), in lifecycle
/// order. `expired` is terminal: only the timeout sweep produces it.
pub const STATUSES: [&str; 5] = ["draft", "approved", "rejected", "promoted", "expired"];

/// The six `project_request.stage` intake phases (0224's CHECK).
pub const STAGES: [&str; 6] = [
    "opened",
    "clarifying",
    "scoping",
    "proposed",
    "accepted",
    "declined",
];

/// The `size_estimate` vocabulary (0224's CHECK).
pub const SIZE_ESTIMATES: [&str; 5] = ["xs", "s", "m", "l", "xl"];

/// The `complexity` vocabulary (0224's CHECK).
pub const COMPLEXITIES: [&str; 4] = ["low", "moderate", "high", "unknown"];

/// The `autonomy` vocabulary (0224's CHECK; the same four as `capability_autonomy.ceiling`).
pub const AUTONOMIES: [&str; 4] = ["off", "assist", "approval", "automatic"];

/// The `scope_kind` vocabulary (0224's CHECK).
pub const SCOPE_KINDS: [&str; 2] = ["programme", "project"];

/// The target `promote` uses when `scope_kind` is NULL (the pre-0224 behaviour was project
/// only, so a legacy request promotes to a project).
pub const DEFAULT_SCOPE_KIND: &str = "project";

/// The deliverable `kind` a promoted project's outputs become.
pub const OUTPUT_DELIVERABLE_KIND: &str = "output";

/// The `approval.kind` / `approval.gate` a clarification question opens with (§6.6 rule 3).
pub const CLARIFY_GATE: &str = "project_request.clarify";

/// The approval kind of a clarification (same string as the gate).
pub const CLARIFY_KIND: &str = "project_request.clarify";

/// The fields a clarification may name as missing (the fields `approve` requires).
pub const APPROVAL_FIELDS: [&str; 6] = [
    "objective",
    "outputs",
    "size_estimate",
    "complexity",
    "autonomy",
    "stage",
];

/// The unresolved window `project_request.timeout` applies (S06 §5.3; S07's open question 4
/// fixes the production default at 24 h).
pub const TIMEOUT_HOURS: i64 = 24;

/// One field-level input refusal carried by [`ProjectRequestStoreError::Invalid`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldIssue {
    /// The input field the refusal names.
    pub field: String,
    /// The stable slug for the refusal (`required`, `invalid_value`, …).
    pub code: String,
    /// A caller-readable explanation.
    pub detail: String,
}

impl FieldIssue {
    /// Build one field issue.
    pub fn new(
        field: impl Into<String>,
        code: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            field: field.into(),
            code: code.into(),
            detail: detail.into(),
        }
    }
}

/// An intake to create (or re-post, keyed by `external_ref`).
#[derive(Clone, Debug)]
pub struct NewProjectRequest {
    /// The bridge's stable id for this request; unique per tenant.
    pub external_ref: String,
    /// Which system sent it (`control-plane`, …).
    pub external_origin: String,
    /// The whole forwarded body; read whole, never filtered.
    pub payload: Value,
    /// The repository the request nominates; copied to the project on promote when the
    /// caller's [`NewProject`] does not name one.
    pub repository_url: Option<String>,
    /// The conversation that produced this intake (0224; `ON DELETE SET NULL`).
    pub conversation_id: Option<Uuid>,
    /// The requesting user (0224; `app_user.id`).
    pub requested_by: Option<Uuid>,
    /// What the request should achieve (non-blank before approve).
    pub objective: Option<String>,
    /// One of [`SIZE_ESTIMATES`], or `None` until set.
    pub size_estimate: Option<String>,
    /// One of [`COMPLEXITIES`], or `None` until set.
    pub complexity: Option<String>,
    /// One of [`AUTONOMIES`], or `None` until set.
    pub autonomy: Option<String>,
    /// The outputs requested; normalised to `[{title, note}]` by the writer.
    pub outputs: Value,
    /// One of [`STAGES`]; `opened` by default.
    pub stage: String,
    /// The requested target kind on promote (`project` or `programme`); no `scope_id` is
    /// required until promote stamps it.
    pub scope_kind: Option<String>,
    /// Output-only: stamped by promote. A caller-supplied non-null value is refused (422 on
    /// `scope_id`).
    pub scope_id: Option<Uuid>,
}

impl NewProjectRequest {
    /// A request with an empty payload and the default intake shape (`stage = opened`,
    /// `outputs = []`).
    pub fn new(external_ref: impl Into<String>, external_origin: impl Into<String>) -> Self {
        Self {
            external_ref: external_ref.into(),
            external_origin: external_origin.into(),
            payload: Value::Object(serde_json::Map::new()),
            repository_url: None,
            conversation_id: None,
            requested_by: None,
            objective: None,
            size_estimate: None,
            complexity: None,
            autonomy: None,
            outputs: serde_json::json!([]),
            stage: "opened".to_owned(),
            scope_kind: None,
            scope_id: None,
        }
    }
}

/// The editable fields of an existing request (a `PUT`/`PATCH` replacement).
///
/// `repository_url` is three-state because the column is nullable: the outer `None` leaves
/// it alone, `Some(None)` clears it, `Some(Some(url))` sets it. The nullable intake text
/// fields (`objective`, `size_estimate`, `complexity`, `autonomy`) and `scope_kind` use the
/// same three-state shape. `scope_id` is output-only (stamped by promote); a supplied value
/// is refused with a typed 422 on `scope_id`.
#[derive(Clone, Debug, Default)]
pub struct ProjectRequestUpdate {
    /// The origin system; unchanged when `None`.
    pub external_origin: Option<String>,
    /// The whole forwarded body; unchanged when `None`.
    pub payload: Option<Value>,
    /// The nominated repository; see the type doc for the three states.
    pub repository_url: Option<Option<String>>,
    /// The conversation that produced the intake; unchanged when `None`.
    pub conversation_id: Option<Uuid>,
    /// The requesting user; unchanged when `None`.
    pub requested_by: Option<Uuid>,
    /// The objective; outer `None` leaves it alone, `Some(None)` clears it.
    pub objective: Option<Option<String>>,
    /// The size estimate; see the type doc for the three states.
    pub size_estimate: Option<Option<String>>,
    /// The complexity; see the type doc for the three states.
    pub complexity: Option<Option<String>>,
    /// The autonomy level; see the type doc for the three states.
    pub autonomy: Option<Option<String>>,
    /// The outputs; unchanged when `None` (`Some([])` clears).
    pub outputs: Option<Value>,
    /// The stage; unchanged when `None`.
    pub stage: Option<String>,
    /// The requested target kind; see the type doc for the three states.
    pub scope_kind: Option<Option<String>>,
    /// Output-only (stamped by promote); a supplied value is refused, not assigned.
    pub scope_id: Option<Option<Uuid>>,
}

/// One `project_request` row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ProjectRequestRecord {
    /// The row id.
    pub id: Uuid,
    /// The bridge's stable id.
    pub external_ref: String,
    /// Which system sent it.
    pub external_origin: String,
    /// The forwarded body.
    pub payload: Value,
    /// One of [`STATUSES`].
    pub status: String,
    /// The project this request became; set by promote for a project target.
    pub project_id: Option<Uuid>,
    /// The nominated repository.
    pub repository_url: Option<String>,
    /// The conversation that produced the intake.
    pub conversation_id: Option<Uuid>,
    /// The requesting user.
    pub requested_by: Option<Uuid>,
    /// What the request should achieve.
    pub objective: Option<String>,
    /// One of [`SIZE_ESTIMATES`].
    pub size_estimate: Option<String>,
    /// One of [`COMPLEXITIES`].
    pub complexity: Option<String>,
    /// One of [`AUTONOMIES`].
    pub autonomy: Option<String>,
    /// The outputs requested (`[{title, note}]`).
    pub outputs: Value,
    /// One of [`STAGES`].
    pub stage: String,
    /// The requested/promoted target kind (`project` or `programme`).
    pub scope_kind: Option<String>,
    /// The promoted target id (stamped by promote; `project` or `programme` id).
    pub scope_id: Option<Uuid>,
    /// The optimistic-concurrency version (`If-Match`).
    pub version: Version,
    /// When the request first arrived.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

/// Why a project-request operation failed.
#[derive(Debug, thiserror::Error)]
pub enum ProjectRequestStoreError {
    /// No such request in this tenant.
    #[error("the project request does not exist in this tenant")]
    NotFound,
    /// The request was already promoted; the caller answers `409` naming the target scope.
    #[error("the project request was already promoted to {scope}")]
    Promoted {
        /// The project the request became (project target only).
        project_id: Option<Uuid>,
        /// The promoted target, e.g. `project <id>` or `programme <id>`.
        scope: String,
    },
    /// The request is `approved`, `promoted` or `expired` and cannot be edited in its current
    /// status (neither re-posted nor updated nor clarified).
    #[error("the project request is {status} and cannot be edited in its current status")]
    Locked {
        /// The status that blocked the write.
        status: String,
    },
    /// The status-guarded transition refused the current status.
    #[error("cannot move the project request from {from} to {to}")]
    Illegal {
        /// The stored status.
        from: String,
        /// The requested status.
        to: &'static str,
    },
    /// Promote was asked of an approved request whose intake stage is not `accepted`.
    #[error(
        "cannot promote the project request: expected status approved and stage accepted, got \
         status {status} and stage {stage}"
    )]
    NotAccepted {
        /// The stored status.
        status: String,
        /// The stored stage.
        stage: String,
    },
    /// A `project_request.definition` was started for this request, but its approval is still
    /// pending (or has not been raised yet); approve and promote must wait for the definition
    /// decision.
    #[error("the project request's definition approval is pending")]
    DefinitionPending,
    /// The latest `project_request.definition` approval linked to this request is not approved.
    #[error("the project request's definition approval is {status}, not approved")]
    DefinitionNotApproved {
        /// The stored approval status (`rejected | voided | expired`).
        status: String,
    },
    /// The request moved between a clarification answer's read and its version-guarded update.
    #[error("the project request moved to version {current}")]
    Stale {
        /// The version the request holds now.
        current: Version,
    },
    /// A status filter outside [`STATUSES`].
    #[error(
        "unknown project request status {0:?}: expected one of draft, approved, rejected, \
         promoted, expired"
    )]
    UnknownStatus(String),
    /// One or more fields failed validation; the caller answers `422` naming each field.
    #[error("the project request input is invalid")]
    Invalid(Vec<FieldIssue>),
    /// Creating the project refused the caller's input (or the database did).
    #[error(transparent)]
    Project(#[from] ProjectStoreError),
    /// Creating the programme refused the caller's input (or the database did).
    #[error(transparent)]
    Portfolio(#[from] PortfolioStoreError),
    /// Writing a project deliverable from the request's outputs refused.
    #[error(transparent)]
    Deliverable(#[from] DeliverableStoreError),
    /// Opening a clarification approval refused.
    #[error(transparent)]
    Approval(#[from] ApprovalStoreError),
    /// The database refused the statement.
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

const COLUMNS: &str = "id, external_ref, external_origin, payload, status, project_id, \
                       repository_url, conversation_id, requested_by, objective, size_estimate, \
                       complexity, autonomy, outputs, stage, scope_kind, scope_id, version, \
                       created_at, updated_at";

#[derive(Debug, sqlx::FromRow)]
struct ProjectRequestRow {
    id: Uuid,
    external_ref: String,
    external_origin: String,
    payload: Value,
    status: String,
    project_id: Option<Uuid>,
    repository_url: Option<String>,
    conversation_id: Option<Uuid>,
    requested_by: Option<Uuid>,
    objective: Option<String>,
    size_estimate: Option<String>,
    complexity: Option<String>,
    autonomy: Option<String>,
    outputs: Value,
    stage: String,
    scope_kind: Option<String>,
    scope_id: Option<Uuid>,
    version: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ProjectRequestRow> for ProjectRequestRecord {
    fn from(row: ProjectRequestRow) -> Self {
        Self {
            id: row.id,
            external_ref: row.external_ref,
            external_origin: row.external_origin,
            payload: row.payload,
            status: row.status,
            project_id: row.project_id,
            repository_url: row.repository_url,
            conversation_id: row.conversation_id,
            requested_by: row.requested_by,
            objective: row.objective,
            size_estimate: row.size_estimate,
            complexity: row.complexity,
            autonomy: row.autonomy,
            outputs: row.outputs,
            stage: row.stage,
            scope_kind: row.scope_kind,
            scope_id: row.scope_id,
            version: version_of(row.version),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

fn invalid(issue: FieldIssue) -> ProjectRequestStoreError {
    ProjectRequestStoreError::Invalid(vec![issue])
}

fn check_vocab(field: &str, value: Option<&str>, allowed: &[&str]) -> Option<FieldIssue> {
    let value = value?;
    if allowed.contains(&value) {
        None
    } else {
        Some(FieldIssue::new(
            field,
            "invalid_value",
            format!("{value:?} is not one of {}", allowed.join(", ")),
        ))
    }
}

fn scope_id_issue() -> FieldIssue {
    FieldIssue::new(
        "scope_id",
        "invalid_value",
        "scope_id is stamped by promote; supply only scope_kind",
    )
}

fn promoted_scope(
    scope_kind: Option<&str>,
    scope_id: Option<Uuid>,
    project_id: Option<Uuid>,
) -> String {
    let kind = scope_kind.unwrap_or("project");
    match scope_id.or(project_id) {
        Some(id) => format!("{kind} {id}"),
        None => kind.to_owned(),
    }
}

/// Normalise an `outputs` document to the canonical `[{ "title": …, "note": … }]` array.
///
/// Intake may send plain strings, `{title, note}` objects, or the intake surface's
/// `{name, selected}` rows (`selected: false` rows are dropped; a present `selected` must be a
/// boolean, never a truthy string). Blank titles and duplicate titles (case-insensitive, trimmed)
/// are refused as a typed field issue.
pub fn normalize_outputs(raw: &Value) -> Result<Value, FieldIssue> {
    let Some(items) = raw.as_array() else {
        return Err(FieldIssue::new(
            "outputs",
            "invalid_value",
            "outputs must be a JSON array",
        ));
    };
    let mut normalized = Vec::with_capacity(items.len());
    let mut seen = std::collections::BTreeSet::new();
    for (index, item) in items.iter().enumerate() {
        let (title, note) = match item {
            Value::String(text) => (text.trim().to_owned(), String::new()),
            Value::Object(map) => {
                let selected = match map.get("selected") {
                    None | Some(Value::Null) => true,
                    Some(Value::Bool(flag)) => *flag,
                    Some(_) => {
                        return Err(FieldIssue::new(
                            "outputs",
                            "invalid_value",
                            format!("outputs[{index}].selected must be a boolean"),
                        ));
                    }
                };
                if !selected {
                    continue;
                }
                let title = map
                    .get("title")
                    .and_then(Value::as_str)
                    .or_else(|| map.get("name").and_then(Value::as_str))
                    .unwrap_or("")
                    .trim()
                    .to_owned();
                let note = match map.get("note") {
                    Some(Value::String(note)) => note.trim().to_owned(),
                    None | Some(Value::Null) => String::new(),
                    Some(_) => {
                        return Err(FieldIssue::new(
                            "outputs",
                            "invalid_value",
                            format!("outputs[{index}].note must be a string"),
                        ));
                    }
                };
                (title, note)
            }
            _ => {
                return Err(FieldIssue::new(
                    "outputs",
                    "invalid_value",
                    format!(
                        "outputs[{index}] must be a string or an object with title (or name) and \
                         note"
                    ),
                ));
            }
        };
        if title.is_empty() {
            return Err(FieldIssue::new(
                "outputs",
                "invalid_value",
                format!("outputs[{index}] has a blank title"),
            ));
        }
        if !seen.insert(title.to_lowercase()) {
            return Err(FieldIssue::new(
                "outputs",
                "invalid_value",
                format!("outputs[{index}] repeats the title {title:?}"),
            ));
        }
        normalized.push(serde_json::json!({ "title": title, "note": note }));
    }
    Ok(Value::Array(normalized))
}

/// Carry an existing output's `note` onto a submitted row whose note is empty.
///
/// The intake surface renders rows as `{name, selected}` only (the emitter reads titles), so a
/// submit returns the titles with no note. `submitted` is a normalised `[{title, note}]` array
/// and `current` is the stored outputs value (any shape [`normalize_outputs`] accepts). Titles
/// match case-insensitively after trimming — the identity `normalize_outputs` dedupes on — and a
/// submitted non-empty note wins over the stored one. A stored title the submit did not select is
/// dropped, exactly as the submit's selection requires.
pub fn preserve_output_notes(submitted: &Value, current: &Value) -> Value {
    let Some(rows) = submitted.as_array() else {
        return submitted.clone();
    };
    let existing: Vec<(String, String)> = match normalize_outputs(current) {
        Ok(value) => value
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|row| {
                let title = row.get("title")?.as_str()?.to_lowercase();
                let note = row.get("note").and_then(Value::as_str).unwrap_or("");
                Some((title, note.to_owned()))
            })
            .collect(),
        // A legacy stored row may carry a shape the strict submitted-input validator refuses
        // (e.g. `{"name": "A", "selected": "yes"}`); fall back to a lenient read so its notes are
        // not silently dropped. Submitted rows alone go through `normalize_outputs`.
        Err(_) => stored_output_pairs(current),
    };
    let merged = rows
        .iter()
        .map(|row| {
            let title = row.get("title").and_then(Value::as_str).unwrap_or("");
            let submitted_note = row.get("note").and_then(Value::as_str).unwrap_or("");
            let note = if submitted_note.is_empty() {
                existing
                    .iter()
                    .find(|(key, _)| key == &title.to_lowercase())
                    .map(|(_, note)| note.clone())
                    .unwrap_or_default()
            } else {
                submitted_note.to_owned()
            };
            serde_json::json!({ "title": title, "note": note })
        })
        .collect();
    Value::Array(merged)
}

/// Best-effort `(title_lowercased, note)` pairs from a stored `outputs` value.
///
/// Reads `title`/`name` + `note` from array rows without the strict `selected` boolean
/// validation, so a legacy stored row still yields its existing notes. A row that is explicitly
/// `selected: false` (boolean) is still dropped, matching [`normalize_outputs`].
fn stored_output_pairs(current: &Value) -> Vec<(String, String)> {
    let Some(items) = current.as_array() else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| match item {
            Value::String(text) => {
                let title = text.trim().to_lowercase();
                (!title.is_empty()).then(|| (title, String::new()))
            }
            Value::Object(map) => {
                if map.get("selected") == Some(&Value::Bool(false)) {
                    return None;
                }
                let title = map
                    .get("title")
                    .and_then(Value::as_str)
                    .or_else(|| map.get("name").and_then(Value::as_str))
                    .unwrap_or("")
                    .trim()
                    .to_lowercase();
                if title.is_empty() {
                    return None;
                }
                let note = map
                    .get("note")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_owned();
                Some((title, note))
            }
            _ => None,
        })
        .collect()
}

/// The `(title, note)` pairs of a normalised outputs array.
fn output_entries(outputs: &Value) -> Result<Vec<(String, String)>, FieldIssue> {
    let normalized = normalize_outputs(outputs)?;
    Ok(normalized
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let title = item.get("title")?.as_str()?.to_owned();
            let note = item
                .get("note")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            Some((title, note))
        })
        .collect())
}

fn empty_optional(value: &Option<String>) -> bool {
    value.as_deref().map(str::trim).is_none_or(str::is_empty)
}

/// The approval fields still missing or invalid on `record` (empty when `approve` may pass).
///
/// This is the one definition of the approve precondition: `approve_project_request_tx`
/// refuses with these names and a clarification approval names the same list.
pub fn missing_for_approval(record: &ProjectRequestRecord) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if record
        .objective
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .is_empty()
    {
        missing.push("objective");
    }
    let outputs_empty = record
        .outputs
        .as_array()
        .is_none_or(|items| items.is_empty());
    if outputs_empty {
        missing.push("outputs");
    }
    if empty_optional(&record.size_estimate) {
        missing.push("size_estimate");
    }
    if empty_optional(&record.complexity) {
        missing.push("complexity");
    }
    if empty_optional(&record.autonomy) {
        missing.push("autonomy");
    }
    if record.stage != "proposed" {
        missing.push("stage");
    }
    missing
}

fn approval_issues(record: &ProjectRequestRecord) -> Vec<FieldIssue> {
    let mut issues = Vec::new();
    if record
        .objective
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .is_empty()
    {
        issues.push(FieldIssue::new(
            "objective",
            "required",
            "approve requires a non-blank objective",
        ));
    }
    if record
        .outputs
        .as_array()
        .is_none_or(|items| items.is_empty())
    {
        issues.push(FieldIssue::new(
            "outputs",
            "required",
            "approve requires a non-empty outputs array",
        ));
    }
    if empty_optional(&record.size_estimate) {
        issues.push(FieldIssue::new(
            "size_estimate",
            "required",
            format!(
                "approve requires size_estimate, one of {}",
                SIZE_ESTIMATES.join(", ")
            ),
        ));
    }
    if empty_optional(&record.complexity) {
        issues.push(FieldIssue::new(
            "complexity",
            "required",
            format!(
                "approve requires complexity, one of {}",
                COMPLEXITIES.join(", ")
            ),
        ));
    }
    if empty_optional(&record.autonomy) {
        issues.push(FieldIssue::new(
            "autonomy",
            "required",
            format!(
                "approve requires autonomy, one of {}",
                AUTONOMIES.join(", ")
            ),
        ));
    }
    if record.stage != "proposed" {
        issues.push(FieldIssue::new(
            "stage",
            "invalid_value",
            format!(
                "approve requires stage \"proposed\", got {:?}",
                record.stage
            ),
        ));
    }
    issues
}

async fn ensure_conversation_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    conversation_id: Option<Uuid>,
    issues: &mut Vec<FieldIssue>,
) -> Result<(), ProjectRequestStoreError> {
    let Some(conversation_id) = conversation_id else {
        return Ok(());
    };
    let present: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM conversation WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(tenant.as_uuid())
    .bind(conversation_id)
    .fetch_one(&mut *conn)
    .await?;
    if !present {
        issues.push(FieldIssue::new(
            "conversation_id",
            "invalid_value",
            "no conversation with this id exists in this tenant",
        ));
    }
    Ok(())
}

async fn ensure_requested_by_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    requested_by: Option<Uuid>,
    issues: &mut Vec<FieldIssue>,
) -> Result<(), ProjectRequestStoreError> {
    let Some(requested_by) = requested_by else {
        return Ok(());
    };
    match ensure_optional_parent_tx(&mut *conn, tenant, Parent::AppUser, Some(requested_by)).await {
        Ok(()) => Ok(()),
        Err(ParentError::NotFound { .. }) => {
            issues.push(FieldIssue::new(
                "requested_by",
                "invalid_value",
                "no app_user with this id exists",
            ));
            Ok(())
        }
        Err(ParentError::Database(error)) => Err(ProjectRequestStoreError::Database(error)),
    }
}

/// Validate a new intake and return its normalised `outputs`.
async fn validate_new_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewProjectRequest,
) -> Result<Value, ProjectRequestStoreError> {
    let mut issues = Vec::new();
    if let Some(issue) = check_vocab(
        "size_estimate",
        input.size_estimate.as_deref(),
        &SIZE_ESTIMATES,
    ) {
        issues.push(issue);
    }
    if let Some(issue) = check_vocab("complexity", input.complexity.as_deref(), &COMPLEXITIES) {
        issues.push(issue);
    }
    if let Some(issue) = check_vocab("autonomy", input.autonomy.as_deref(), &AUTONOMIES) {
        issues.push(issue);
    }
    if let Some(issue) = check_vocab("stage", Some(input.stage.as_str()), &STAGES) {
        issues.push(issue);
    }
    if let Some(issue) = check_vocab("scope_kind", input.scope_kind.as_deref(), &SCOPE_KINDS) {
        issues.push(issue);
    }
    if input.scope_id.is_some() {
        issues.push(scope_id_issue());
    }
    let outputs = match normalize_outputs(&input.outputs) {
        Ok(outputs) => outputs,
        Err(issue) => {
            issues.push(issue);
            serde_json::json!([])
        }
    };
    ensure_conversation_tx(&mut *conn, tenant, input.conversation_id, &mut issues).await?;
    ensure_requested_by_tx(&mut *conn, tenant, input.requested_by, &mut issues).await?;
    if !issues.is_empty() {
        return Err(ProjectRequestStoreError::Invalid(issues));
    }
    Ok(outputs)
}

/// The status conflict a re-post at `external_ref` meets, when the stored row refuses edits.
///
/// `promoted` becomes [`ProjectRequestStoreError::Promoted`] naming the promoted scope;
/// `approved` and `expired` become [`ProjectRequestStoreError::Locked`]. A `draft`/`rejected`
/// row is editable and returns `None`.
async fn existing_blocker_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    external_ref: &str,
) -> Result<Option<ProjectRequestStoreError>, sqlx::Error> {
    #[derive(sqlx::FromRow)]
    struct ExistingBlockerRow {
        status: String,
        project_id: Option<Uuid>,
        scope_kind: Option<String>,
        scope_id: Option<Uuid>,
    }
    let existing: Option<ExistingBlockerRow> = sqlx::query_as(
        "SELECT status, project_id, scope_kind, scope_id FROM project_request
          WHERE tenant_id = $1 AND external_ref = $2",
    )
    .bind(tenant.as_uuid())
    .bind(external_ref)
    .fetch_optional(&mut *conn)
    .await?;
    Ok(match existing {
        Some(ExistingBlockerRow {
            status,
            project_id,
            scope_kind,
            scope_id,
        }) if status == "promoted" => Some(ProjectRequestStoreError::Promoted {
            project_id,
            scope: promoted_scope(scope_kind.as_deref(), scope_id, project_id),
        }),
        Some(ExistingBlockerRow { status, .. }) if status != "draft" && status != "rejected" => {
            Some(ProjectRequestStoreError::Locked { status })
        }
        _ => None,
    })
}

/// Create or re-post an intake, idempotent on `(tenant, external_ref)`.
///
/// One statement does the work: a fresh key inserts; an existing `draft`/`rejected` row
/// absorbs the new payload (and a `rejected` row re-opens as `draft`) and bumps its version;
/// an `approved`/`promoted`/`expired` row matches the `DO UPDATE … WHERE` and returns no row,
/// which is then classified by a follow-up `SELECT` — `promoted` becomes
/// [`ProjectRequestStoreError::Promoted`] with the promoted scope, `approved` and `expired`
/// become [`ProjectRequestStoreError::Locked`]. The conflict is read before the input is
/// validated, so replaying a promoted `external_ref` with an invalid body is still the `409`
/// conflict, never a `422`.
pub async fn create_project_request_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &NewProjectRequest,
) -> Result<ProjectRequestRecord, ProjectRequestStoreError> {
    if let Some(blocker) = existing_blocker_tx(&mut *conn, tenant, &input.external_ref).await? {
        return Err(blocker);
    }
    let outputs = validate_new_tx(&mut *conn, tenant, input).await?;
    let sql = format!(
        "INSERT INTO project_request (tenant_id, external_ref, external_origin, payload,
                                      repository_url, conversation_id, requested_by, objective,
                                      size_estimate, complexity, autonomy, outputs, stage,
                                      scope_kind, scope_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
         ON CONFLICT (tenant_id, external_ref) DO UPDATE
            SET payload = EXCLUDED.payload,
                external_origin = EXCLUDED.external_origin,
                repository_url = EXCLUDED.repository_url,
                conversation_id = EXCLUDED.conversation_id,
                requested_by = EXCLUDED.requested_by,
                objective = EXCLUDED.objective,
                size_estimate = EXCLUDED.size_estimate,
                complexity = EXCLUDED.complexity,
                autonomy = EXCLUDED.autonomy,
                outputs = EXCLUDED.outputs,
                stage = EXCLUDED.stage,
                scope_kind = EXCLUDED.scope_kind,
                scope_id = EXCLUDED.scope_id,
                status = CASE
                    WHEN project_request.status = 'rejected' THEN 'draft'
                    ELSE project_request.status
                END,
                version = project_request.version + 1,
                updated_at = now()
          WHERE project_request.status IN ('draft', 'rejected')
         RETURNING {COLUMNS}"
    );
    let row: Option<ProjectRequestRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&input.external_ref)
        .bind(&input.external_origin)
        .bind(&input.payload)
        .bind(&input.repository_url)
        .bind(input.conversation_id)
        .bind(input.requested_by)
        .bind(&input.objective)
        .bind(&input.size_estimate)
        .bind(&input.complexity)
        .bind(&input.autonomy)
        .bind(&outputs)
        .bind(&input.stage)
        .bind(&input.scope_kind)
        .bind(input.scope_id)
        .fetch_optional(&mut *conn)
        .await?;
    if let Some(row) = row {
        return Ok(row.into());
    }

    // No row: a concurrent transaction moved the row to a status that refuses edits between
    // the pre-read and the statement. Report what is stored now.
    match existing_blocker_tx(&mut *conn, tenant, &input.external_ref).await? {
        Some(blocker) => Err(blocker),
        // The unique key guarantees a row exists unless it vanished under us.
        None => Err(ProjectRequestStoreError::NotFound),
    }
}

/// Read one intake inside the caller's scoped transaction.
pub async fn get_project_request_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ProjectRequestRecord>, ProjectRequestStoreError> {
    let sql = format!("SELECT {COLUMNS} FROM project_request WHERE tenant_id = $1 AND id = $2");
    let row: Option<ProjectRequestRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Lock one project request row (`FOR UPDATE`) and read it. The definition orchestration takes
/// this lock so two starts or two syntheses for the same request serialise on the row before
/// either reads the definition markers or raises an approval.
pub async fn lock_project_request_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<Option<ProjectRequestRecord>, ProjectRequestStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM project_request WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let row: Option<ProjectRequestRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// True when a definition has been started for the request: a `project_request.definition`
/// approval linked in `meta`, or the definition-brief architecture artefact written by
/// `definition_start`. The marker does not depend on the brief's governed-asset kind or on the
/// request's `scope_kind`, so changing `scope_kind` on a draft cannot start a second definition.
pub async fn definition_started_for_request_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    request_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let started: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM approval
              WHERE tenant_id = $1
                AND kind = 'project_request.definition'
                AND (meta->>'project_request_id' = $2 OR meta->>'request_id' = $2)
         ) OR EXISTS (
             SELECT 1 FROM architecture_artifact
              WHERE tenant_id = $1
                AND meta->>'role' = 'definition_brief'
                AND meta->>'project_request_id' = $2
         )",
    )
    .bind(tenant.as_uuid())
    .bind(request_id.to_string())
    .fetch_one(&mut *conn)
    .await?;
    Ok(started)
}

/// The newest `project_request.definition` approval linked to a request, in any status
/// (`pending | approved | rejected | expired | voided`).
pub async fn latest_definition_approval_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    request_id: Uuid,
) -> Result<Option<(Uuid, String)>, sqlx::Error> {
    let row: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT id, status
           FROM approval
          WHERE tenant_id = $1
            AND kind = 'project_request.definition'
            AND (meta->>'project_request_id' = $2 OR meta->>'request_id' = $2)
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(request_id.to_string())
    .fetch_optional(&mut *conn)
    .await?;
    Ok(row)
}

/// Gate a request on its definition approval when one was started: a request with no definition
/// keeps the existing approve → promote path; a request with a started definition needs its
/// latest `project_request.definition` approval `approved` first.
async fn ensure_definition_approved_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    request_id: Uuid,
) -> Result<(), ProjectRequestStoreError> {
    if !definition_started_for_request_tx(&mut *conn, tenant, request_id).await? {
        return Ok(());
    }
    match latest_definition_approval_tx(&mut *conn, tenant, request_id).await? {
        Some((_, status)) if status == "approved" => Ok(()),
        Some((_, status)) if status == "pending" => {
            Err(ProjectRequestStoreError::DefinitionPending)
        }
        Some((_, status)) => Err(ProjectRequestStoreError::DefinitionNotApproved { status }),
        None => Err(ProjectRequestStoreError::DefinitionPending),
    }
}

/// One page of intakes, newest first, keyset on `(created_at, id)`.
///
/// `status` is validated against [`STATUSES`]; `cursor` is the pair from the last row of the
/// previous page — encode and decode it with
/// [`crate::actions::encode_time_cursor`] / [`crate::actions::decode_time_cursor`], the
/// workspace's one cursor codec (CONTRACT §5).
pub async fn list_project_requests_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    status: Option<&str>,
    cursor: Option<(DateTime<Utc>, Uuid)>,
    limit: i64,
) -> Result<Vec<ProjectRequestRecord>, ProjectRequestStoreError> {
    if let Some(status) = status
        && !STATUSES.contains(&status)
    {
        return Err(ProjectRequestStoreError::UnknownStatus(status.to_owned()));
    }
    let sql = format!(
        "SELECT {COLUMNS}
           FROM project_request
          WHERE tenant_id = $1
            AND ($2::text IS NULL OR status = $2)
            AND ($3::timestamptz IS NULL OR (created_at, id) < ($3, $4))
          ORDER BY created_at DESC, id DESC
          LIMIT $5"
    );
    let rows: Vec<ProjectRequestRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(status)
        .bind(cursor.map(|c| c.0))
        .bind(cursor.map(|c| c.1))
        .bind(limit.max(1))
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Replace the editable fields of an intake, guarded by its status and version.
///
/// Only `draft` and `rejected` requests are editable: every other stored status is refused
/// with [`ProjectRequestStoreError::Locked`] (the caller answers `409 request_not_editable`),
/// checked after the row is locked and **before** the version comparison so any version on a
/// locked request is the status refusal, not a `412`. `Ok(None)` means the row is absent
/// **or** the version is stale; the caller re-reads once to tell `404` from `412` (the
/// contract [`crate::list::update_list_tx`] uses). The `external_ref` is the idempotency key
/// and is never edited.
pub async fn update_project_request_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    update: &ProjectRequestUpdate,
    expected_version: Version,
) -> Result<Option<ProjectRequestRecord>, ProjectRequestStoreError> {
    let expected = i64::try_from(expected_version.get()).unwrap_or(i64::MAX);
    let sql = format!(
        "SELECT {COLUMNS} FROM project_request WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let current: Option<ProjectRequestRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let Some(current) = current else {
        return Ok(None);
    };
    if current.status != "draft" && current.status != "rejected" {
        return Err(ProjectRequestStoreError::Locked {
            status: current.status.clone(),
        });
    }
    if current.version != expected {
        return Ok(None);
    }

    let external_origin = update
        .external_origin
        .clone()
        .unwrap_or_else(|| current.external_origin.clone());
    let payload = update.payload.clone().unwrap_or(current.payload.clone());
    let repository_url = match &update.repository_url {
        None => current.repository_url.clone(),
        Some(value) => value.clone(),
    };
    let conversation_id = update.conversation_id.or(current.conversation_id);
    let requested_by = update.requested_by.or(current.requested_by);
    let objective = match &update.objective {
        None => current.objective.clone(),
        Some(value) => value.clone(),
    };
    let size_estimate = match &update.size_estimate {
        None => current.size_estimate.clone(),
        Some(value) => value.clone(),
    };
    let complexity = match &update.complexity {
        None => current.complexity.clone(),
        Some(value) => value.clone(),
    };
    let autonomy = match &update.autonomy {
        None => current.autonomy.clone(),
        Some(value) => value.clone(),
    };
    let stage = update
        .stage
        .clone()
        .unwrap_or_else(|| current.stage.clone());
    let scope_kind = match &update.scope_kind {
        None => current.scope_kind.clone(),
        Some(value) => value.clone(),
    };
    let scope_id = match &update.scope_id {
        None => current.scope_id,
        Some(value) => *value,
    };

    let mut issues = Vec::new();
    if let Some(issue) = check_vocab("size_estimate", size_estimate.as_deref(), &SIZE_ESTIMATES) {
        issues.push(issue);
    }
    if let Some(issue) = check_vocab("complexity", complexity.as_deref(), &COMPLEXITIES) {
        issues.push(issue);
    }
    if let Some(issue) = check_vocab("autonomy", autonomy.as_deref(), &AUTONOMIES) {
        issues.push(issue);
    }
    if let Some(issue) = check_vocab("stage", Some(stage.as_str()), &STAGES) {
        issues.push(issue);
    }
    if let Some(issue) = check_vocab("scope_kind", scope_kind.as_deref(), &SCOPE_KINDS) {
        issues.push(issue);
    }
    if update.scope_id.is_some() {
        issues.push(scope_id_issue());
    }
    let outputs = match &update.outputs {
        None => current.outputs.clone(),
        Some(raw) => match normalize_outputs(raw) {
            Ok(outputs) => outputs,
            Err(issue) => {
                issues.push(issue);
                current.outputs.clone()
            }
        },
    };
    if update.conversation_id.is_some() {
        ensure_conversation_tx(&mut *conn, tenant, conversation_id, &mut issues).await?;
    }
    if update.requested_by.is_some() {
        ensure_requested_by_tx(&mut *conn, tenant, requested_by, &mut issues).await?;
    }
    if !issues.is_empty() {
        return Err(ProjectRequestStoreError::Invalid(issues));
    }

    let sql = format!(
        "UPDATE project_request
            SET external_origin = $3,
                payload = $4,
                repository_url = $5,
                conversation_id = $6,
                requested_by = $7,
                objective = $8,
                size_estimate = $9,
                complexity = $10,
                autonomy = $11,
                outputs = $12,
                stage = $13,
                scope_kind = $14,
                scope_id = $15,
                version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND version = $16
          RETURNING {COLUMNS}"
    );
    let row: Option<ProjectRequestRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(&external_origin)
        .bind(&payload)
        .bind(&repository_url)
        .bind(conversation_id)
        .bind(requested_by)
        .bind(&objective)
        .bind(&size_estimate)
        .bind(&complexity)
        .bind(&autonomy)
        .bind(&outputs)
        .bind(&stage)
        .bind(&scope_kind)
        .bind(scope_id)
        .bind(expected)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(row.map(Into::into))
}

/// Approve a `draft`/`rejected` request at `stage = 'proposed'`.
///
/// The status transition is checked first (an already `approved`, `promoted` or `expired`
/// request is [`ProjectRequestStoreError::Illegal`], CONTRACT §3), then the intake
/// preconditions: a non-blank objective, non-empty outputs, size, complexity and autonomy
/// set, and `stage = 'proposed'`. A refusal is a typed 422 naming every unmet field and
/// writes nothing. On success the request is `status = 'approved'` and `stage = 'accepted'`.
pub async fn approve_project_request_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<ProjectRequestRecord, ProjectRequestStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM project_request WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let current: Option<ProjectRequestRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let record: ProjectRequestRecord = current.ok_or(ProjectRequestStoreError::NotFound)?.into();
    if record.status != "draft" && record.status != "rejected" {
        return Err(ProjectRequestStoreError::Illegal {
            from: record.status,
            to: "approved",
        });
    }
    let issues = approval_issues(&record);
    if !issues.is_empty() {
        return Err(ProjectRequestStoreError::Invalid(issues));
    }
    ensure_definition_approved_tx(&mut *conn, tenant, id).await?;
    let sql = format!(
        "UPDATE project_request
            SET status = 'approved', stage = 'accepted', version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {COLUMNS}"
    );
    let row: ProjectRequestRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Reject a `draft`/`rejected` request: `status = 'rejected'`, `stage = 'declined'`.
/// A promoted request keeps its promotion.
pub async fn reject_project_request_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<ProjectRequestRecord, ProjectRequestStoreError> {
    let current: Option<String> = sqlx::query_scalar(
        "SELECT status FROM project_request WHERE tenant_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let from = current.ok_or(ProjectRequestStoreError::NotFound)?;
    if from != "draft" && from != "rejected" {
        return Err(ProjectRequestStoreError::Illegal {
            from,
            to: "rejected",
        });
    }
    let sql = format!(
        "UPDATE project_request
            SET status = 'rejected', stage = 'declined', version = version + 1,
                updated_at = now()
          WHERE tenant_id = $1 AND id = $2
          RETURNING {COLUMNS}"
    );
    let row: ProjectRequestRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&mut *conn)
        .await?;
    Ok(row.into())
}

/// Expire every `draft` intake created before `created_before`, in place (S06 §5.3,
/// `project_request.timeout`; S07 §5.4).
///
/// Only `draft` is unresolved: `approved` is waiting on a human promote, and
/// `rejected`/`promoted`/`expired` are already terminal. The status guard is also the
/// idempotency witness — a second sweep matches nothing and returns no row, so a caller that
/// announces each returned row cannot announce it twice. The row is never deleted; its bumped
/// `version` makes the expiry visible to every reader.
pub async fn expire_stale_project_requests_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    created_before: DateTime<Utc>,
) -> Result<Vec<ProjectRequestRecord>, sqlx::Error> {
    let sql = format!(
        "UPDATE project_request
            SET status = 'expired', version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND status = 'draft' AND created_at < $2
          RETURNING {COLUMNS}"
    );
    let rows: Vec<ProjectRequestRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(created_before)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

/// Lock an approved/accepted request for promotion to `expected_kind`.
async fn lock_promotable(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    expected_kind: &str,
) -> Result<ProjectRequestRecord, ProjectRequestStoreError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM project_request WHERE tenant_id = $1 AND id = $2 FOR UPDATE"
    );
    let current: Option<ProjectRequestRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let record: ProjectRequestRecord = current.ok_or(ProjectRequestStoreError::NotFound)?.into();
    if record.status != "approved" {
        return Err(ProjectRequestStoreError::Illegal {
            from: record.status,
            to: "promoted",
        });
    }
    if record.stage != "accepted" {
        return Err(ProjectRequestStoreError::NotAccepted {
            status: record.status,
            stage: record.stage,
        });
    }
    ensure_definition_approved_tx(&mut *conn, tenant, id).await?;
    if let Some(stored) = record.scope_kind.as_deref()
        && stored != expected_kind
    {
        return Err(invalid(FieldIssue::new(
            "scope_kind",
            "invalid_value",
            format!("the request's scope_kind is {stored:?}, not {expected_kind:?}"),
        )));
    }
    Ok(record)
}

/// Promote an `approved`/`accepted` request to a **project**, in this transaction.
///
/// The project is written through [`insert_project_tx`], so the same parent resolution and
/// key rules as `projects.create` apply; the request row then carries `status='promoted'`,
/// `stage` unchanged (`accepted`), `project_id`, `scope_kind='project'`, `scope_id` (the new
/// project id) and a bumped version. Nothing here calls an action or opens a second
/// transaction.
///
/// Two fields are filled from the request when the caller leaves them empty: `owner_user_id`
/// falls back to `actor`, and `repo_url` falls back to the request's `repository_url`. An
/// explicit value in `input` always wins.
///
/// The new project's `autonomy_ceiling` is set to the request's `autonomy` (migration 0225),
/// and the request's normalised `outputs` become `project_deliverable` rows in this same
/// transaction (kind [`OUTPUT_DELIVERABLE_KIND`], description = the output's note). A request
/// whose stored `scope_kind` is `programme` is refused; `None` defaults to `project`.
pub async fn promote_project_request_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    input: &NewProject,
    actor: Option<Uuid>,
) -> Result<ProjectRequestRecord, ProjectRequestStoreError> {
    let request = lock_promotable(&mut *conn, tenant, id, "project").await?;
    let entries = output_entries(&request.outputs).map_err(invalid)?;
    if entries.len() as i64 > MAX_PER_PROJECT {
        return Err(invalid(FieldIssue::new(
            "outputs",
            "invalid_value",
            format!(
                "a project holds at most {MAX_PER_PROJECT} deliverables; outputs has {}",
                entries.len()
            ),
        )));
    }

    let mut project_input = input.clone();
    if project_input.owner_user_id.is_none() {
        project_input.owner_user_id = actor;
    }
    if project_input.repo_url.is_none() {
        project_input.repo_url = request.repository_url.clone();
    }
    let project = insert_project_tx(&mut *conn, tenant, &project_input).await?;
    // Architecture-governed promoted projects carry the nine ADM phase nodes like any other
    // architecture-governed create (conveyor#3137 ADMP3.1).
    crate::architecture::materialise_adm_phases_for_project_tx(
        &mut *conn,
        tenant,
        project.id,
        project.project_type_code.as_deref(),
        &project.meta,
    )
    .await
    .map_err(|error| match error {
        crate::architecture::ArchitectureStoreError::Database(error) => {
            ProjectRequestStoreError::Database(error)
        }
        other => ProjectRequestStoreError::Database(sqlx::Error::Protocol(other.to_string())),
    })?;

    if let Some(autonomy) = request.autonomy.as_deref() {
        sqlx::query("UPDATE project SET autonomy_ceiling = $3 WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(project.id)
            .bind(autonomy)
            .execute(&mut *conn)
            .await?;
    }

    for (title, note) in entries {
        insert_deliverable_tx(
            &mut *conn,
            tenant,
            &NewDeliverable {
                project_id: project.id,
                name: title,
                kind: OUTPUT_DELIVERABLE_KIND.to_owned(),
                description: note,
                meta: serde_json::json!({
                    "source": "project_request",
                    "project_request_id": request.id.to_string(),
                }),
            },
        )
        .await?;
    }

    let sql = format!(
        "UPDATE project_request
            SET status = 'promoted', project_id = $3, scope_kind = 'project', scope_id = $3,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'approved'
          RETURNING {COLUMNS}"
    );
    let row: Option<ProjectRequestRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(project.id)
        .fetch_optional(&mut *conn)
        .await?;
    // The `FOR UPDATE` above serialises the transition, so a zero-row UPDATE here is
    // unreachable; report absence rather than unwrapping.
    row.map(Into::into)
        .ok_or(ProjectRequestStoreError::NotFound)
}

/// Promote an `approved`/`accepted` request to a **programme**, in this transaction.
///
/// The programme is written through [`create_programme_tx`] — the store path
/// `programmes.create` uses — so the default portfolio and value stream apply; the request
/// row then carries `status='promoted'`, `stage` unchanged (`accepted`), `scope_kind =
/// 'programme'`, `scope_id` (the new programme id) and a bumped version. `project_id` stays
/// NULL and `outputs` stay on the request (they become deliverables when a first project
/// exists). The new programme's `autonomy_ceiling` is set to the request's `autonomy`.
///
/// A request whose stored `scope_kind` is `project` is refused; `None` is accepted only
/// because the caller explicitly selected the programme target.
pub async fn promote_project_request_to_programme_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
    input: &NewProgrammeRow,
    actor: Option<Uuid>,
) -> Result<ProjectRequestRecord, ProjectRequestStoreError> {
    let request = lock_promotable(&mut *conn, tenant, id, "programme").await?;
    let mut programme_input = input.clone();
    if programme_input.owner_user_id.is_none() {
        programme_input.owner_user_id = actor;
    }
    let programme = create_programme_tx(&mut *conn, tenant, &programme_input).await?;

    if let Some(autonomy) = request.autonomy.as_deref() {
        sqlx::query("UPDATE programme SET autonomy_ceiling = $3 WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(programme.id)
            .bind(autonomy)
            .execute(&mut *conn)
            .await?;
    }

    let sql = format!(
        "UPDATE project_request
            SET status = 'promoted', scope_kind = 'programme', scope_id = $3,
                version = version + 1, updated_at = now()
          WHERE tenant_id = $1 AND id = $2 AND status = 'approved'
          RETURNING {COLUMNS}"
    );
    let row: Option<ProjectRequestRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(programme.id)
        .fetch_optional(&mut *conn)
        .await?;
    row.map(Into::into)
        .ok_or(ProjectRequestStoreError::NotFound)
}

/// Why opening a `project_request.clarify` approval failed.
#[derive(Debug, thiserror::Error)]
pub enum ClarificationOpenError {
    /// The request-level refusal (unknown request, invalid `missing_fields`, database, …).
    #[error(transparent)]
    Store(#[from] ProjectRequestStoreError),
    /// A pending `project_request.clarify` approval with different content already exists for
    /// this request; the caller answers `409 conflict` naming the existing approval.
    #[error(
        "a pending clarification approval {approval_id} already exists for this project \
         request with different content"
    )]
    Conflict {
        /// The pending approval that already holds the question.
        approval_id: Uuid,
    },
}

/// The clarification approval an [`ensure_project_request_clarification_tx`] call resolved to.
#[derive(Clone, Debug)]
pub struct OpenedClarification {
    /// The pending `project_request.clarify` approval: newly inserted or the existing one.
    pub approval: Approval,
    /// True when this call inserted the approval row; false when an identical pending
    /// approval was returned as-is (so the caller emits no second event).
    pub created: bool,
}

/// Whether a stored pending clarification carries the requested fields and question.
///
/// `missing_fields` is compared as a set (the input is trimmed, deduplicated and order is not
/// significant); the question is compared as the effective `description` the approval stores.
fn clarification_matches(meta: &Value, named: &[String], description: &str) -> bool {
    let Some(stored_fields) = meta.get("missing_fields").and_then(Value::as_array) else {
        return false;
    };
    if stored_fields.len() != named.len() {
        return false;
    }
    let mut stored: Vec<&str> = Vec::with_capacity(stored_fields.len());
    for field in stored_fields {
        let Some(field) = field.as_str() else {
            return false;
        };
        stored.push(field.trim());
    }
    let mut requested: Vec<&str> = named.iter().map(String::as_str).collect();
    stored.sort_unstable();
    requested.sort_unstable();
    if stored != requested {
        return false;
    }
    let stored_description = meta
        .get("description")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    stored_description == description.trim()
}

/// Open — or reuse — a `kind = 'project_request.clarify'` approval naming the request's missing
/// fields.
///
/// Clarification is a question and therefore an approval (§6.6 rule 3): `approval.kind` is
/// free text (0002), so no migration is needed. The approval carries
/// `meta.requires_answer = true` (the one decision writer refuses an empty note),
/// `meta.project_request_id`, `meta.missing_fields`, a `meta.description` and
/// `meta.target = "project_request:<id>"`. `requested_by` is the principal who raised the
/// question — the approval's requester (the caller), **not** the project request's owner: the
/// owner is the intended answerer and the separation rule refuses the approval's requester
/// from deciding it. Any `app_user` is resolved by [`insert_approval_tx`]; the request owner
/// stays on `project_request.requested_by`.
///
/// Only `draft` and `rejected` requests accept a clarification question: any other stored
/// status is [`ProjectRequestStoreError::Locked`] (the caller answers `409 conflict`), checked
/// inside the same locked read that serialises concurrent callers.
///
/// At most one `project_request.clarify` approval is pending per request. The request row is
/// locked so concurrent calls serialise; when a pending approval already exists, an identical
/// request (`missing_fields` as a set and the effective question — the default question is
/// independent of the order of `missing_fields`) returns it with `created = false` (no second
/// row), and a differing request is [`ClarificationOpenError::Conflict`] naming the pending
/// approval. A terminal approval (`approved`, `rejected`, `voided`, `expired`) is not pending,
/// so a fresh question may open.
pub async fn ensure_project_request_clarification_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    request_id: Uuid,
    requested_by: Option<Uuid>,
    missing_fields: &[String],
    question: Option<&str>,
) -> Result<OpenedClarification, ClarificationOpenError> {
    let exists: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT id, status FROM project_request WHERE tenant_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(request_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(ProjectRequestStoreError::from)?;
    let Some((_, status)) = exists else {
        return Err(ProjectRequestStoreError::NotFound.into());
    };
    if !matches!(status.as_str(), "draft" | "rejected") {
        return Err(ProjectRequestStoreError::Locked { status }.into());
    }
    if missing_fields.is_empty() {
        return Err(invalid(FieldIssue::new(
            "missing_fields",
            "required",
            "name at least one missing field",
        ))
        .into());
    }
    let mut issues = Vec::new();
    let mut named: Vec<String> = Vec::with_capacity(missing_fields.len());
    for field in missing_fields {
        let key = field.trim();
        if !APPROVAL_FIELDS.contains(&key) {
            issues.push(FieldIssue::new(
                "missing_fields",
                "invalid_value",
                format!(
                    "{key:?} is not one of the approval fields {}",
                    APPROVAL_FIELDS.join(", ")
                ),
            ));
        } else if !named.iter().any(|seen| seen == key) {
            named.push(key.to_owned());
        }
    }
    if !issues.is_empty() {
        return Err(ProjectRequestStoreError::Invalid(issues).into());
    }
    let description = question
        .map(str::trim)
        .filter(|question| !question.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| {
            // The default question names the same fields in a deterministic order, so a repeat
            // that only reorders `missing_fields` still resolves to the same pending approval.
            let mut ordered: Vec<&str> = named.iter().map(String::as_str).collect();
            ordered.sort_unstable();
            format!(
                "Clarify the project request: the approval is missing {}",
                ordered.join(", ")
            )
        });

    #[derive(Debug, sqlx::FromRow)]
    struct PendingClarificationRow {
        id: Uuid,
        meta: Value,
    }
    let pending: Option<PendingClarificationRow> = sqlx::query_as(
        "SELECT id, meta
           FROM approval
          WHERE tenant_id = $1 AND kind = $2 AND status = 'pending'
            AND meta->>'project_request_id' = $3
            AND meta->>'question_kind' IS DISTINCT FROM 'request_type'
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(CLARIFY_KIND)
    .bind(request_id.to_string())
    .fetch_optional(&mut *conn)
    .await
    .map_err(ProjectRequestStoreError::from)?;
    if let Some(pending) = pending {
        if !clarification_matches(&pending.meta, &named, &description) {
            return Err(ClarificationOpenError::Conflict {
                approval_id: pending.id,
            });
        }
        let existing = get_approval_tx(&mut *conn, tenant, pending.id)
            .await
            .map_err(ProjectRequestStoreError::from)?
            .ok_or(ProjectRequestStoreError::Approval(
                ApprovalStoreError::NotFound,
            ))?;
        return Ok(OpenedClarification {
            approval: existing.approval,
            created: false,
        });
    }

    let meta = serde_json::json!({
        "requires_answer": true,
        "project_request_id": request_id.to_string(),
        "missing_fields": Value::Array(named.iter().cloned().map(Value::String).collect()),
        "description": description,
        "target": format!("project_request:{request_id}"),
    });
    let mut new = NewApproval::new(CLARIFY_GATE, CLARIFY_KIND);
    new.requested_by = requested_by;
    new.meta = meta;
    let approval = insert_approval_tx(&mut *conn, tenant, &new)
        .await
        .map_err(ProjectRequestStoreError::from)?;
    Ok(OpenedClarification {
        approval,
        created: true,
    })
}

/// Open a `kind = 'project_request.clarify'` approval, reusing an identical pending one.
///
/// `requested_by` is the principal who raised the question (the approval's requester), never
/// the request's owner — see [`ensure_project_request_clarification_tx`]. The
/// [`ensure_project_request_clarification_tx`] rule also applies: an identical pending
/// approval is returned without a second row; differing content is
/// [`ClarificationOpenError::Conflict`] naming the pending approval. Callers that must know
/// whether a row was inserted (to announce it once) call the `ensure_` variant instead.
pub async fn open_project_request_clarification_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    request_id: Uuid,
    requested_by: Option<Uuid>,
    missing_fields: &[String],
    question: Option<&str>,
) -> Result<Approval, ClarificationOpenError> {
    Ok(ensure_project_request_clarification_tx(
        conn,
        tenant,
        request_id,
        requested_by,
        missing_fields,
        question,
    )
    .await?
    .approval)
}

/// Apply the answer recorded on a `project_request.clarify` approval to its request.
///
/// The answer is the approval decision's note / `item_decisions`. `item_decisions`, when it
/// is a JSON object, maps request field names (`objective`, `size_estimate`, `complexity`,
/// `autonomy`, `outputs`, `stage`) to their values. When `item_decisions` does not supply
/// `objective` and the clarification named `objective` as missing (or named no fields), the
/// non-empty decision note becomes the objective — the free-text answer. Unknown keys are
/// ignored; the request update validates and normalises every supplied value and bumps the
/// request's version.
///
/// A decision other than `approve`, a missing decision, or an answer carrying no fields is a
/// typed refusal (`Invalid`).
pub async fn apply_project_request_clarification_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<ProjectRequestRecord, ProjectRequestStoreError> {
    let approval = get_approval_tx(&mut *conn, tenant, approval_id)
        .await?
        .ok_or_else(|| {
            invalid(FieldIssue::new(
                "approval_id",
                "invalid_value",
                "no approval with this id exists in this tenant",
            ))
        })?;
    if approval.approval.kind != CLARIFY_KIND {
        return Err(invalid(FieldIssue::new(
            "approval_id",
            "invalid_value",
            format!(
                "the approval kind is {:?}, not {CLARIFY_KIND:?}",
                approval.approval.kind
            ),
        )));
    }
    let request_id = approval
        .meta
        .get("project_request_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| {
            invalid(FieldIssue::new(
                "approval_id",
                "invalid_value",
                "the clarification approval names no project_request_id",
            ))
        })?;

    #[derive(Debug, sqlx::FromRow)]
    struct DecisionRow {
        decision: String,
        note: String,
        item_decisions: Option<Value>,
    }
    let decision: Option<DecisionRow> = sqlx::query_as(
        "SELECT decision, note, item_decisions
           FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(approval_id)
    .fetch_optional(&mut *conn)
    .await?;
    let decision = decision.ok_or_else(|| {
        invalid(FieldIssue::new(
            "approval_id",
            "missing",
            "the clarification approval has no recorded decision",
        ))
    })?;
    if decision.decision != "approve" {
        return Err(invalid(FieldIssue::new(
            "decision",
            "invalid_value",
            "a clarification answer is recorded as an approve decision with the answer in its \
             note or item_decisions",
        )));
    }

    let current = get_project_request_tx(&mut *conn, tenant, request_id)
        .await?
        .ok_or(ProjectRequestStoreError::NotFound)?;

    let mut objective: Option<Option<String>> = None;
    let mut size_estimate: Option<Option<String>> = None;
    let mut complexity: Option<Option<String>> = None;
    let mut autonomy: Option<Option<String>> = None;
    let mut outputs: Option<Value> = None;
    let mut stage: Option<String> = None;
    let mut issues = Vec::new();
    match decision.item_decisions.as_ref() {
        None | Some(Value::Null) => {}
        Some(Value::Object(map)) => {
            let text_value = |field: &str, value: &Value, issues: &mut Vec<FieldIssue>| match value
            {
                Value::String(raw) => {
                    let trimmed = raw.trim();
                    if trimmed.is_empty() {
                        Some(None)
                    } else {
                        Some(Some(trimmed.to_owned()))
                    }
                }
                _ => {
                    issues.push(FieldIssue::new(
                        "item_decisions",
                        "invalid_value",
                        format!("item_decisions.{field} must be a string"),
                    ));
                    None
                }
            };
            if let Some(value) = map.get("objective") {
                objective = text_value("objective", value, &mut issues);
            }
            if let Some(value) = map.get("size_estimate") {
                size_estimate = text_value("size_estimate", value, &mut issues);
            }
            if let Some(value) = map.get("complexity") {
                complexity = text_value("complexity", value, &mut issues);
            }
            if let Some(value) = map.get("autonomy") {
                autonomy = text_value("autonomy", value, &mut issues);
            }
            if let Some(value) = map.get("outputs") {
                outputs = Some(value.clone());
            }
            if let Some(value) = map.get("stage") {
                match value {
                    Value::String(raw) => stage = Some(raw.trim().to_owned()),
                    _ => issues.push(FieldIssue::new(
                        "item_decisions",
                        "invalid_value",
                        "item_decisions.stage must be a string",
                    )),
                }
            }
        }
        Some(_) => issues.push(FieldIssue::new(
            "item_decisions",
            "invalid_value",
            "item_decisions must be a JSON object keyed by request field",
        )),
    }
    let note = decision.note.trim();
    if objective.is_none() && !note.is_empty() {
        let named_objective = approval
            .meta
            .get("missing_fields")
            .and_then(Value::as_array)
            .map(|fields| {
                fields.is_empty()
                    || fields
                        .iter()
                        .filter_map(Value::as_str)
                        .any(|field| field == "objective")
            })
            .unwrap_or(true);
        if named_objective {
            objective = Some(Some(note.to_owned()));
        }
    }
    if !issues.is_empty() {
        return Err(ProjectRequestStoreError::Invalid(issues));
    }
    if objective.is_none()
        && size_estimate.is_none()
        && complexity.is_none()
        && autonomy.is_none()
        && outputs.is_none()
        && stage.is_none()
    {
        return Err(invalid(FieldIssue::new(
            "answer",
            "required",
            "the clarification decision carried no request fields",
        )));
    }
    let patch = ProjectRequestUpdate {
        objective,
        size_estimate,
        complexity,
        autonomy,
        outputs,
        stage,
        ..ProjectRequestUpdate::default()
    };
    match update_project_request_tx(&mut *conn, tenant, request_id, &patch, current.version).await?
    {
        Some(record) => Ok(record),
        None => match get_project_request_tx(&mut *conn, tenant, request_id).await? {
            Some(fresh) => Err(ProjectRequestStoreError::Stale {
                current: fresh.version,
            }),
            None => Err(ProjectRequestStoreError::NotFound),
        },
    }
}

// The transition guard is tested against a live database in
// `crates/store/tests/s07_store.rs`; the vocabulary assertions below need no database.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_vocabularies_match_the_checks() {
        assert_eq!(
            STATUSES,
            ["draft", "approved", "rejected", "promoted", "expired"]
        );
        assert_eq!(
            STAGES,
            [
                "opened",
                "clarifying",
                "scoping",
                "proposed",
                "accepted",
                "declined"
            ]
        );
        assert_eq!(SIZE_ESTIMATES, ["xs", "s", "m", "l", "xl"]);
        assert_eq!(COMPLEXITIES, ["low", "moderate", "high", "unknown"]);
        assert_eq!(AUTONOMIES, ["off", "assist", "approval", "automatic"]);
        assert_eq!(SCOPE_KINDS, ["programme", "project"]);
    }

    #[test]
    fn outputs_normalise_strings_and_objects_and_refuse_bad_shapes() {
        let normalized = normalize_outputs(&serde_json::json!([
            "Business case",
            {"title": "Delivery plan", "note": "phase one"},
            {"name": "Architecture", "selected": true},
            {"name": "Dropped", "selected": false}
        ]))
        .expect("valid outputs");
        assert_eq!(
            normalized,
            serde_json::json!([
                {"title": "Business case", "note": ""},
                {"title": "Delivery plan", "note": "phase one"},
                {"title": "Architecture", "note": ""}
            ])
        );
        assert!(matches!(
            normalize_outputs(&serde_json::json!(["A", "a"])),
            Err(FieldIssue { ref field, ref code, .. })
                if field.as_str() == "outputs" && code.as_str() == "invalid_value"
        ));
        assert!(matches!(
            normalize_outputs(&serde_json::json!([{"title": " "}])),
            Err(FieldIssue { ref field, .. }) if field.as_str() == "outputs"
        ));
        assert!(normalize_outputs(&serde_json::json!("not-an-array")).is_err());
        // `selected` is a boolean or absent, never a truthy string (the surface's row rule).
        assert!(matches!(
            normalize_outputs(&serde_json::json!([{"name": "A", "selected": "yes"}])),
            Err(FieldIssue { ref field, ref code, .. })
                if field.as_str() == "outputs" && code.as_str() == "invalid_value"
        ));
    }

    #[test]
    fn submitted_outputs_keep_existing_notes_by_case_insensitive_title() {
        let submitted = normalize_outputs(&serde_json::json!([
            {"name": "Business case", "selected": true},
            {"name": "delivery plan", "selected": true},
            {"name": "New output", "selected": true}
        ]))
        .expect("normalised submit rows");
        let current = serde_json::json!([
            {"title": "Business case", "note": "one page"},
            {"title": "Delivery Plan", "note": "phase two"},
            {"title": "Dropped", "note": "saying goodbye"}
        ]);
        assert_eq!(
            preserve_output_notes(&submitted, &current),
            serde_json::json!([
                {"title": "Business case", "note": "one page"},
                {"title": "delivery plan", "note": "phase two"},
                {"title": "New output", "note": ""}
            ])
        );
        // A non-empty submitted note wins over the stored one.
        let edited = serde_json::json!([{"title": "Business case", "note": "rewritten"}]);
        assert_eq!(
            preserve_output_notes(&edited, &current),
            serde_json::json!([{"title": "Business case", "note": "rewritten"}])
        );
        assert_eq!(
            preserve_output_notes(&serde_json::json!([]), &current),
            serde_json::json!([])
        );
    }

    #[test]
    fn legacy_stored_rows_keep_their_notes() {
        let submitted = normalize_outputs(&serde_json::json!([
            {"name": "Legacy output", "selected": true},
            {"name": "New output", "selected": true}
        ]))
        .expect("normalised submit rows");
        // A legacy stored row whose `selected` is not a boolean: strict `normalize_outputs`
        // refuses it, but the note must survive into the submit.
        let legacy = serde_json::json!([
            {"name": "legacy output", "selected": "yes", "note": "kept from the legacy row"},
            {"title": "Other", "selected": false, "note": "dropped by selection"},
            {"title": "Legacy output", "selected": true, "note": "duplicate title, ignored"}
        ]);
        assert!(
            normalize_outputs(&legacy).is_err(),
            "the fixture is outside the strict stored shape"
        );
        assert_eq!(
            preserve_output_notes(&submitted, &legacy),
            serde_json::json!([
                {"title": "Legacy output", "note": "kept from the legacy row"},
                {"title": "New output", "note": ""}
            ])
        );
    }
}
