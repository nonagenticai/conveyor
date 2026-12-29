//! The organisation spine's actions (SPEC_V2 §4.1–§4.4, §10.4; T0, issue #34 P3).
//!
//! The families, one declaration each — HTTP, MCP and OpenAPI are projections of the same
//! `#[crate::action]`:
//!
//! - `industries.*` — the top of the spine;
//! - `departments.*` — extended in `handlers.rs` with the industry placement;
//! - `job_catalogue.*` — the position, its draft anatomy and its ordered departments;
//! - `jobs.*` — §10.4's names for the catalogue lifecycle (`create|update|release|retire`),
//!   over the same `job_catalogue` and `job_release` store paths (#2318);
//! - `job_releases.*` — publish compiles and hashes; a release is never edited;
//! - `job_bindings.*` — pin one release to one executor; the registry refuses an unserved kind,
//!   and `resolve` reads the newest active binding for a development role name;
//! - `job_authorities.*` — the tenant's meta-role × action matrix (SPEC_V2 §6.7), read and
//!   changed as tenant data rather than as a database edit.
//!
//! Writes are `organisation:write` (admin/kata_executor); reads are `organisation:read` (open).
//! No action here writes a raw SQL update: the store functions own the invariants and the
//! optimistic-concurrency preconditions.

use conveyor_domain::executor::{BindingError, ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store as store;
use conveyor_store::organisation::OrganisationStoreError;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::FieldError;
use crate::views::{EmptyIn, Page, PageIn};

// ── views ────────────────────────────────────────────────────────────────────────────────

/// Read one row by id.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct OrganisationIdIn {
    /// The row id, resolved under the caller's tenant.
    pub id: Uuid,
}

/// One industry.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct IndustryOut {
    /// Row id.
    pub id: String,
    /// Stable slug.
    pub key: String,
    /// Display name.
    pub name: String,
    /// `active | retired`.
    pub status: String,
    /// Free metadata.
    pub meta: Value,
    /// The row version.
    pub version: i64,
    /// When the row was created.
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// When the row last changed.
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// `industries.create`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct IndustryCreateIn {
    /// Stable slug (`^[a-z][a-z0-9_-]{1,63}$`).
    pub key: String,
    /// Display name.
    pub name: String,
    /// Free metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// One ordered placement of a job in a department.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct JobDepartmentOut {
    /// The department id.
    pub department_id: String,
    /// The department's display name.
    pub name: String,
    /// 1-based order.
    pub ordinal: i32,
    /// The job's primary department.
    pub is_primary: bool,
}

/// One catalogue position.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct JobOut {
    /// Row id.
    pub id: String,
    /// Stable job key.
    pub key: String,
    /// The industry.
    pub industry_id: String,
    /// The job family.
    pub family: String,
    /// Display title.
    pub title: String,
    /// `draft | active | retired`.
    pub status: String,
    /// The editable draft anatomy.
    pub definition: Value,
    /// Free metadata.
    pub meta: Value,
    /// The ordered placement.
    pub departments: Vec<JobDepartmentOut>,
    /// The row version.
    pub version: i64,
    /// When the row was created.
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// When the row last changed.
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// One placement in a create/update input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct JobDepartmentIn {
    /// The department (must belong to the job's industry).
    pub department_id: Uuid,
    /// 1-based order; the set must be 1..=n.
    pub ordinal: i32,
    /// Exactly one placement is primary.
    pub is_primary: bool,
}

/// `job_catalogue.create`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct JobCreateIn {
    /// Stable job key (`^[a-z][a-z0-9_]{1,63}$`).
    pub job_key: String,
    /// The industry the job belongs to.
    pub industry_id: Uuid,
    /// The job family (`engineering`).
    #[serde(default)]
    pub family: String,
    /// Display title.
    pub title: String,
    /// The draft anatomy (§4.2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<Value>,
    /// Free metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
    /// The ordered placement, 1..=n, exactly one primary.
    pub departments: Vec<JobDepartmentIn>,
}

/// `job_catalogue.update` — the mutable half, with an If-Match style version.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct JobUpdateIn {
    /// The job id.
    pub id: Uuid,
    /// The version the caller last saw.
    pub version: i64,
    /// New title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// New family.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// New draft anatomy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<Value>,
    /// New metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
    /// A replacement placement; omit to keep the current one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub departments: Option<Vec<JobDepartmentIn>>,
    /// `active` requests activation: the job stays `draft` until a different principal approves
    /// the `job_activation` gate this opens. `draft` and `retired` are refused — a job is
    /// created as a draft, and retirement is `job_catalogue.retire`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// `job_catalogue.list` — the catalogue's search filters and page (SPEC_V2 §4.6).
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct JobListIn {
    /// Case-insensitive substring of the job key (the position's code).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Case-insensitive substring of a capability the job declares in its draft anatomy or has
    /// bound to a release.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability: Option<String>,
    /// Case-insensitive substring of the name of a department the job is placed in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub department: Option<String>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// `job_catalogue.retire`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct JobRetireIn {
    /// The job id.
    pub id: Uuid,
    /// The version the caller last saw.
    pub version: i64,
}

/// One immutable release.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReleaseOut {
    /// Row id.
    pub id: String,
    /// The job it compiles.
    pub job_id: String,
    /// SHA-256 of the canonical snapshot.
    pub release_hash: String,
    /// The frozen snapshot.
    pub release_snapshot: Value,
    /// `published | retired | withdrawn`.
    pub status: String,
    /// The bookkeeping version (the snapshot never changes).
    pub version: i64,
    /// When the release was compiled.
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Why the release was withdrawn, when it was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub withdrawn_reason: Option<String>,
    /// When the release was withdrawn, when it was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub withdrawn_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// `job_releases.publish`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReleasePublishIn {
    /// The job whose current definition is compiled.
    pub job_id: Uuid,
}

// ── P4: withdraw + read-only conflict preview ────────────────────────────────────────────

/// `job_releases.retire`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReleaseRetireIn {
    /// The release id.
    pub id: Uuid,
}

/// `job_releases.withdraw`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReleaseWithdrawIn {
    /// The release id.
    pub id: Uuid,
    /// The version the caller last saw (the optimistic-concurrency guard).
    pub version: i64,
    /// Why the release is withdrawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// `job_releases.preview_conflicts`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReleasePreviewConflictsIn {
    /// The release whose pin set is checked against the apply detector.
    pub release_id: Uuid,
}

/// One pin conflict on the wire.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PinConflictOut {
    /// Stable slug (`pin_mismatch`, `required_pin_missing`, `invalid_pins`, `anatomy_invalid`).
    pub kind: String,
    /// The pin kind/field.
    pub pin: String,
    /// What conflicts.
    pub detail: String,
}

/// `job_releases.preview_conflicts` output: the read-only conflict preview.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReleasePreviewConflictsOut {
    /// The release checked.
    pub release_id: String,
    /// The release row's version at preview time.
    pub version: i64,
    /// The release's status at preview time.
    pub status: String,
    /// The deterministic conflicts, identical to what the apply/cut path would report.
    pub conflicts: Vec<PinConflictOut>,
    /// Whether the preview transaction was read-only (measured by Postgres).
    pub read_only: bool,
}

/// `job_releases.list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ReleaseListIn {
    /// The job.
    pub job_id: Uuid,
}

/// One binding.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BindingOut {
    /// Row id.
    pub id: String,
    /// The job.
    pub job_id: String,
    /// The pinned release row.
    pub release_id: String,
    /// The pinned release hash.
    pub release_hash: String,
    /// The executor kind slug.
    pub executor_kind: String,
    /// `draft | active | retired`.
    pub status: String,
    /// The executable process (`procedure`).
    pub process_id: Option<String>,
    /// The agent configuration (`internal_agent`).
    pub capability_agent_id: Option<String>,
    /// The capability the binding narrows.
    pub capability_id: Option<String>,
    /// `department_scope`, authority, limits override.
    pub meta: Value,
    /// The row version.
    pub version: i64,
    /// When the row was created.
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// When the row last changed.
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// `job_bindings.create`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BindingCreateIn {
    /// The job.
    pub job_id: Uuid,
    /// The release to pin; it must belong to the job.
    pub release_id: Uuid,
    /// The executor kind (`procedure` or `internal_agent`, or any registered kind).
    pub executor_kind: String,
    /// The executable process, for a `procedure` binding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process_id: Option<Uuid>,
    /// The agent configuration, for an `internal_agent` binding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_agent_id: Option<Uuid>,
    /// The capability the binding narrows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability_id: Option<Uuid>,
    /// `department_scope`, authority, limits override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
    /// `draft`, or omitted to open the activation gate; `active` is refused
    /// (`409 job_binding_approval_required`). A binding is never born live: only an approved
    /// decision flips it to active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// `job_bindings.retire`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BindingRetireIn {
    /// The binding id.
    pub id: Uuid,
    /// The version the caller last saw.
    pub version: i64,
}

/// `job_bindings.list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BindingListIn {
    /// The job.
    pub job_id: Uuid,
}

/// `job_bindings.resolve`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RoleResolutionIn {
    /// The development role name — a `job_catalogue.job_key` / role-agent key (`reviewer`,
    /// `release_manager`, …).
    pub role: String,
}

/// `job_bindings.resolve` result: the newest active binding and its role metadata.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RoleResolutionOut {
    /// The active binding id.
    pub id: String,
    /// The resolved role key (`job_catalogue.job_key`).
    pub role: String,
    /// The job the binding pins.
    pub job_id: String,
    /// The pinned release row.
    pub release_id: String,
    /// The pinned release hash.
    pub release_hash: String,
    /// The executor kind slug.
    pub executor_kind: String,
    /// `active`.
    pub status: String,
    /// The executable process (`procedure`).
    pub process_id: Option<String>,
    /// The agent configuration (`internal_agent`).
    pub capability_agent_id: Option<String>,
    /// The capability the binding narrows.
    pub capability_id: Option<String>,
    /// `department_scope`, authority, limits override.
    pub meta: Value,
    /// The row version.
    pub version: i64,
    /// When the row was created.
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// When the row last changed.
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

// ── mapping ──────────────────────────────────────────────────────────────────────────────

fn industry_view(row: &store::organisation::IndustryRow) -> IndustryOut {
    IndustryOut {
        id: row.id.to_string(),
        key: row.key.clone(),
        name: row.name.clone(),
        status: row.status.clone(),
        meta: row.meta.clone(),
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

/// One job plus its ordered placement.
async fn job_view(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    row: &store::organisation::JobRow,
) -> Result<JobOut, ActionError> {
    let placements = store::organisation::job_placements_tx(&mut *conn, tenant, row.id)
        .await
        .map_err(|error| store_error(error, "job_catalogue"))?;
    Ok(JobOut {
        id: row.id.to_string(),
        key: row.job_key.clone(),
        industry_id: row.industry_id.to_string(),
        family: row.family.clone(),
        title: row.title.clone(),
        status: row.status.clone(),
        definition: row.definition.clone(),
        meta: row.meta.clone(),
        departments: placements
            .iter()
            .map(|p| JobDepartmentOut {
                department_id: p.department_id.to_string(),
                name: p.department_name.clone(),
                ordinal: p.ordinal,
                is_primary: p.is_primary,
            })
            .collect(),
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

fn release_view(row: &store::organisation::ReleaseRow) -> ReleaseOut {
    ReleaseOut {
        id: row.id.to_string(),
        job_id: row.job_id.to_string(),
        release_hash: row.release_hash.clone(),
        release_snapshot: row.release_snapshot.clone(),
        status: row.status.clone(),
        version: row.version,
        created_at: row.created_at,
        withdrawn_reason: row.withdrawn_reason.clone(),
        withdrawn_at: row.withdrawn_at,
    }
}

fn binding_view(row: &store::organisation::BindingRow) -> BindingOut {
    BindingOut {
        id: row.id.to_string(),
        job_id: row.job_id.to_string(),
        release_id: row.release_id.to_string(),
        release_hash: row.release_hash.clone(),
        executor_kind: row.executor_kind.clone(),
        status: row.status.clone(),
        process_id: row.process_id.map(|id| id.to_string()),
        capability_agent_id: row.capability_agent_id.map(|id| id.to_string()),
        capability_id: row.capability_id.map(|id| id.to_string()),
        meta: row.meta.clone(),
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

/// Map a store refusal onto the wire.
fn organisation_error(error: OrganisationStoreError, action: &str) -> ActionError {
    match error {
        OrganisationStoreError::NotFound(what) => {
            ActionError::resource_not_found(&format!("such {what}"))
        }
        OrganisationStoreError::DepartmentNotInIndustry => invalid(
            "departments",
            "department_industry_mismatch",
            "every department of a job must belong to the job's industry",
        ),
        OrganisationStoreError::InvalidPlacement => invalid(
            "departments",
            "invalid_placement",
            "the placement must be ordered 1..=n with exactly one primary",
        ),
        // SPEC_V2 §4.1: the compile refuses an unresolved draft instead of hashing it.
        OrganisationStoreError::ReleaseNotReady { kind, department } => ActionError::new(
            409,
            "release_not_ready",
            format!(
                "the required kind {kind:?} has no resolvable value for department {department:?}"
            ),
        )
        .with_errors(vec![FieldError {
            field: "kind".to_owned(),
            code: "required".to_owned(),
            detail: format!(
                "kind {kind:?} is required by {department:?} and no layer sets a value"
            ),
        }]),
        OrganisationStoreError::DepartmentConflict {
            kind,
            left_department,
            left_value,
            right_department,
            right_value,
        } => ActionError::new(
            422,
            "department_conflict",
            format!(
                "kind {kind:?} is {left_value} in department {left_department:?} and \
                 {right_value} in department {right_department:?}; a job-layer value must \
                 resolve it"
            ),
        )
        .with_errors(vec![FieldError {
            field: "kind".to_owned(),
            code: "department_conflict".to_owned(),
            detail: format!(
                "departments {left_department:?} and {right_department:?} set {kind:?} to \
                 different values"
            ),
        }]),
        OrganisationStoreError::ReleaseJobMismatch => invalid(
            "release_id",
            "release_job_mismatch",
            "the release does not belong to that job",
        ),
        OrganisationStoreError::VersionMismatch(what) => {
            ActionError::precondition(format!("the {what} moved; re-read it and retry"))
        }
        OrganisationStoreError::JobNotLive { status } => ActionError::new(
            409,
            "job_not_live",
            format!("the job is {status}; only an active job may publish a release or be bound"),
        ),
        OrganisationStoreError::JobNotDraft { status } => ActionError::new(
            409,
            "job_not_draft",
            format!("the job is {status}; only a draft job can be activated"),
        ),
        OrganisationStoreError::Executor(error) => executor_error(error),
        OrganisationStoreError::UnknownStatus(raw) => {
            tracing::error!(status = %raw, "a stored organisation status is outside the domain");
            ActionError::internal()
        }
        OrganisationStoreError::StaleRelease {
            binding_hash,
            requested_hash,
        } => ActionError::new(
            409,
            "job_binding_stale",
            format!(
                "the binding pins release {binding_hash} but the run requested {requested_hash}"
            ),
        ),
        OrganisationStoreError::ReleaseAnatomyInvalid(fields) => ActionError::new(
            422,
            "release.anatomy_invalid",
            "the release's execution anatomy is invalid",
        )
        .with_errors(
            fields
                .into_iter()
                .map(|field| crate::spec::FieldError {
                    field: field.field,
                    code: field.code,
                    detail: field.detail,
                })
                .collect(),
        ),
        OrganisationStoreError::BindingKindMismatch { binding, release } => invalid(
            "executor_kind",
            "binding_kind_mismatch",
            format!("the binding names {binding:?} but the release declares {release:?}"),
        ),
        OrganisationStoreError::LayerReleaseNotReady { kind, department } => ActionError::new(
            409,
            "release_not_ready",
            format!(
                "the required knowledge kind {kind:?} has no value for department {department:?}"
            ),
        ),
        OrganisationStoreError::LayerDepartmentConflict { kind, departments } => ActionError::new(
            422,
            "department_conflict",
            format!(
                "{} disagree on knowledge kind {kind:?}; a job-layer row must resolve it",
                departments.join(", ")
            ),
        ),
        OrganisationStoreError::UnknownLayerLevel(level) => invalid(
            "level",
            "invalid_layer",
            format!("{level:?} is not a knowledge-layer level"),
        ),
        OrganisationStoreError::InUse {
            target,
            id,
            referrer,
        } => ActionError::new(
            409,
            "in_use",
            format!(
                "in_use: the {target} {id} is still referenced by {referrer}; retirement is refused"
            ),
        ),
        OrganisationStoreError::Terminal { target, id, status } => ActionError::new(
            409,
            "invalid_state",
            format!("invalid_state: the {target} {id} is {status}; retirement is terminal"),
        ),
        OrganisationStoreError::ReleaseWithdrawn { id } => ActionError::new(
            409,
            "release_withdrawn",
            format!("release_withdrawn: release {id} is withdrawn; it cannot be applied"),
        ),
        OrganisationStoreError::PinConflict {
            release_id,
            conflicts,
        } => {
            let detail = match release_id {
                Some(id) => format!("release_pin_conflict: release {id} has conflicting pins"),
                None => "release_pin_conflict: the release pins conflict".to_owned(),
            };
            let errors = conflicts
                .into_iter()
                .map(|conflict| FieldError {
                    field: conflict.pin,
                    code: conflict.kind,
                    detail: conflict.detail,
                })
                .collect();
            ActionError::new(409, "release_pin_conflict", detail).with_errors(errors)
        }
        OrganisationStoreError::Database(error) => store_error(error, action),
    }
}

/// The executor contract's refusals are `422`s that name the field.
fn executor_error(error: BindingError) -> ActionError {
    match error {
        BindingError::InvalidKind(kind) => invalid(
            "executor_kind",
            "invalid_executor_kind",
            format!("{kind:?} is not a valid executor kind"),
        ),
        BindingError::UnknownKind(kind) => invalid(
            "executor_kind",
            "unknown_executor_kind",
            format!("{kind:?} is not a registered executor kind"),
        ),
        BindingError::NoExecutor => invalid(
            "executor_kind",
            "binding_without_executor",
            "a binding names a process or a capability agent",
        ),
        BindingError::MissingProcess => invalid(
            "process_id",
            "missing_process",
            "a procedure binding must name a process",
        ),
        BindingError::MissingAgent => invalid(
            "capability_agent_id",
            "missing_capability_agent",
            "an internal_agent binding must name a capability agent",
        ),
        BindingError::MissingDeliveryAgent => invalid(
            "capability_agent_id",
            "missing_capability_agent",
            "a delivery binding must name a capability agent",
        ),
        BindingError::DuplicateKind(kind) => {
            tracing::error!(kind, "the executor registry refused a duplicate kind");
            ActionError::internal()
        }
    }
}

fn placement_in(input: &[JobDepartmentIn]) -> Vec<store::organisation::PlacementIn> {
    input
        .iter()
        .map(|row| store::organisation::PlacementIn {
            department_id: row.department_id,
            ordinal: row.ordinal,
            is_primary: row.is_primary,
        })
        .collect()
}

/// The approval gate kind that authorises a job binding going live (v1-p44-2, SPEC_V2 §4.4).
pub(crate) const BINDING_GATE_KIND: &str = "job_binding";

/// The activation gate's name: the action whose effect it authorises, so the approvals screen
/// renders it as that action. §5.4's requester exclusion is unconditional (ledger v1-w4b-4), so
/// the person who created the binding can never approve its activation.
pub(crate) const BINDING_GATE: &str = "job_bindings.create";

/// What a `job_bindings.create` request asks for.
///
/// A binding is never born live: only an approved decision flips it to `active`, so there are
/// exactly two shapes — an explicit `draft` (inert, no gate) or no status (a draft plus the
/// activation gate). An explicit `active` is refused rather than silently downgraded, so a
/// caller that asks to bypass the gate learns it did not succeed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BindingActivation {
    /// An explicit `draft`: create the binding inert and open no gate.
    Draft,
    /// No status: create the binding draft and open the gate that activates it.
    Gated,
}

fn status_in(raw: Option<&str>) -> Result<BindingActivation, ActionError> {
    match raw {
        None => Ok(BindingActivation::Gated),
        Some("draft") => Ok(BindingActivation::Draft),
        Some("active") => Err(ActionError::new(
            409,
            "job_binding_approval_required",
            "a binding goes live only through an approved decision: omit `status` to open the \
             activation gate and have it decided by another principal",
        )),
        Some("retired") => Err(invalid(
            "status",
            "invalid_value",
            "a new binding is draft; retire is its own action",
        )),
        other => Err(invalid(
            "status",
            "invalid_value",
            format!("{other:?} is not draft"),
        )),
    }
}

/// The approval gate kind that authorises a job going live (v1-w1a-4, SPEC_V2 §4.3).
pub(crate) const JOB_ACTIVATION_GATE_KIND: &str = "job_activation";

/// The job activation gate's name: the action whose effect it authorises, so the approvals
/// screen renders it as that action. The requester exclusion is §5.4's and unconditional, so
/// the person who requested activation can never approve it.
pub(crate) const JOB_ACTIVATION_GATE: &str = "job_catalogue.update";

/// Whether a `job_catalogue.update` request asks for activation (SPEC_V2 §4.3).
///
/// `status: "active"` is the one lifecycle request this action carries: the patch applies to
/// the draft and a `job_activation` gate opens; only an approved decision flips the job. The
/// other statuses are the birth state or have their own action, so they are refused `422
/// invalid_value` rather than silently ignored.
fn job_status_update(raw: Option<&str>) -> Result<bool, ActionError> {
    match raw {
        None => Ok(false),
        Some("active") => Ok(true),
        Some("draft") => Err(invalid(
            "status",
            "invalid_value",
            "a job is created as a draft; `active` requests activation and `retired` is \
             `job_catalogue.retire`",
        )),
        Some("retired") => Err(invalid(
            "status",
            "invalid_value",
            "retirement is its own action (`job_catalogue.retire`)",
        )),
        other => Err(invalid(
            "status",
            "invalid_value",
            format!("{other:?} is not a job status"),
        )),
    }
}

// ── industries ───────────────────────────────────────────────────────────────────────────

/// Create one industry.
#[crate::action(
    name = "industries.create",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn industries_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IndustryCreateIn,
) -> Result<IndustryOut, ActionError> {
    let key = input.key.trim();
    let name = input.name.trim();
    if key.is_empty() || name.is_empty() {
        return Err(invalid(
            if key.is_empty() { "key" } else { "name" },
            "required",
            "must not be empty",
        ));
    }
    let row = store::organisation::industry_create_tx(
        &mut *tx,
        ctx.tenant,
        &store::organisation::NewIndustry {
            key: key.to_owned(),
            name: name.to_owned(),
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| organisation_error(error, "industries.create"))?;
    Ok(industry_view(&row))
}

/// Read one industry.
#[crate::action(
    name = "industries.get",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn industries_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OrganisationIdIn,
) -> Result<IndustryOut, ActionError> {
    let row = store::organisation::industry_get_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| organisation_error(error, "industries.get"))?;
    Ok(industry_view(&row))
}

/// Every industry of the tenant.
#[crate::action(
    name = "industries.list",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn industries_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    _input: EmptyIn,
) -> Result<Vec<IndustryOut>, ActionError> {
    let rows = store::organisation::industries_list_tx(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| store_error(error, "industries.list"))?;
    Ok(rows.iter().map(industry_view).collect())
}

// ── job catalogue ────────────────────────────────────────────────────────────────────────

/// Create one catalogue position and its ordered placement.
#[crate::action(
    name = "job_catalogue.create",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_catalogue_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: JobCreateIn,
) -> Result<JobOut, ActionError> {
    let job_key = input.job_key.trim();
    let title = input.title.trim();
    if job_key.is_empty() || title.is_empty() {
        return Err(invalid(
            if job_key.is_empty() {
                "job_key"
            } else {
                "title"
            },
            "required",
            "must not be empty",
        ));
    }
    let row = store::organisation::job_create_tx(
        &mut *tx,
        ctx.tenant,
        &store::organisation::NewJob {
            job_key: job_key.to_owned(),
            industry_id: input.industry_id,
            family: input.family.trim().to_owned(),
            title: title.to_owned(),
            // A created position starts as a draft; activation is an update.
            status: "draft".to_owned(),
            definition: input.definition.unwrap_or_else(|| serde_json::json!({})),
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
            departments: placement_in(&input.departments),
        },
    )
    .await
    // The label follows the invoked name: `jobs.create` shares this path (#2318).
    .map_err(|error| organisation_error(error, ctx.action))?;
    job_view(&mut *tx, ctx.tenant, &row).await
}

/// Update the mutable half of a catalogue position.
#[crate::action(
    name = "job_catalogue.update",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_catalogue_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: JobUpdateIn,
) -> Result<JobOut, ActionError> {
    let activation = job_status_update(input.status.as_deref())?;
    if activation {
        // Only a draft is curated into a live job; an active or retired one has no activation
        // edge (SPEC_V2 §4.3: `409 job_not_draft`).
        let current = store::organisation::job_get_tx(&mut *tx, ctx.tenant, input.id)
            .await
            .map_err(|error| organisation_error(error, ctx.action))?;
        if current.status != "draft" {
            return Err(organisation_error(
                OrganisationStoreError::JobNotDraft {
                    status: current.status,
                },
                ctx.action,
            ));
        }
    }
    let patch = store::organisation::JobPatch {
        title: input.title.map(|title| title.trim().to_owned()),
        family: input.family.map(|family| family.trim().to_owned()),
        definition: input.definition,
        meta: input.meta,
        departments: input.departments.as_deref().map(placement_in),
    };
    let row =
        store::organisation::job_update_tx(&mut *tx, ctx.tenant, input.id, input.version, &patch)
            .await
            .map_err(|error| organisation_error(error, ctx.action))?;
    if activation {
        // The job stays draft; the gate is the only path to `active` (v1-w1a-4).
        open_job_activation_gate(&mut *tx, &ctx, &row).await?;
    }
    job_view(&mut *tx, ctx.tenant, &row).await
}

/// Retire a catalogue position.
#[crate::action(
    name = "job_catalogue.retire",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_catalogue_retire(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: JobRetireIn,
) -> Result<JobOut, ActionError> {
    let row = store::organisation::job_retire_tx(&mut *tx, ctx.tenant, input.id, input.version)
        .await
        .map_err(|error| organisation_error(error, ctx.action))?;
    job_view(&mut *tx, ctx.tenant, &row).await
}

/// Read one catalogue position.
#[crate::action(
    name = "job_catalogue.get",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_catalogue_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OrganisationIdIn,
) -> Result<JobOut, ActionError> {
    let row = store::organisation::job_get_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| organisation_error(error, "job_catalogue.get"))?;
    job_view(&mut *tx, ctx.tenant, &row).await
}

/// One page of catalogue positions: searchable by code, capability and department, with a
/// stable `(job_key, id)` keyset (SPEC_V2 §4.6).
#[crate::action(
    name = "job_catalogue.list",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_catalogue_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: JobListIn,
) -> Result<Page<JobOut>, ActionError> {
    let limit = store::actions::clamp_limit(input.page.limit);
    let after = decode_job_cursor(input.page.cursor.as_deref())?;
    // One extra row decides whether a next page exists; it is not returned.
    let mut rows = store::organisation::jobs_list_tx(
        &mut *tx,
        ctx.tenant,
        &store::organisation::JobListQuery {
            code: search_term(input.code.as_deref()),
            capability: search_term(input.capability.as_deref()),
            department: search_term(input.department.as_deref()),
            after: after.as_ref().map(|(job_key, id)| (job_key.as_str(), *id)),
            limit: limit + 1,
        },
    )
    .await
    .map_err(|error| store_error(error, "job_catalogue.list"))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|row| encode_job_cursor(&row.job_key, row.id))
    } else {
        None
    };
    let mut items = Vec::with_capacity(rows.len());
    for row in &rows {
        items.push(job_view(&mut *tx, ctx.tenant, row).await?);
    }
    Ok(Page { items, next_cursor })
}

/// Encode the `(job_key, id)` keyset cursor.
fn encode_job_cursor(job_key: &str, id: Uuid) -> String {
    serde_json::to_string(&(job_key, id)).unwrap_or_else(|_| "[]".to_owned())
}

/// Decode a catalogue cursor; a malformed one is a 422 naming the field.
fn decode_job_cursor(cursor: Option<&str>) -> Result<Option<(String, Uuid)>, ActionError> {
    let Some(raw) = cursor else {
        return Ok(None);
    };
    serde_json::from_str::<(String, Uuid)>(raw)
        .map(Some)
        .map_err(|_| {
            invalid(
                "cursor",
                "invalid_cursor",
                "a job cursor is the [job_key, id] pair the previous page returned",
            )
        })
}

/// A search term, trimmed; blank means no filter.
fn search_term(raw: Option<&str>) -> Option<&str> {
    raw.map(str::trim).filter(|term| !term.is_empty())
}

// ── releases ─────────────────────────────────────────────────────────────────────────────

/// Compile and publish the job's current definition as an immutable release.
#[crate::action(
    name = "job_releases.publish",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_releases_publish(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReleasePublishIn,
) -> Result<ReleaseOut, ActionError> {
    let row = store::organisation::job_release_publish_tx(&mut *tx, ctx.tenant, input.job_id)
        .await
        .map_err(|error| organisation_error(error, ctx.action))?;
    Ok(release_view(&row))
}

/// Retire a release (its frozen snapshot is untouched).
#[crate::action(
    name = "job_releases.retire",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_releases_retire(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReleaseRetireIn,
) -> Result<ReleaseOut, ActionError> {
    let row = store::organisation::job_release_retire_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| organisation_error(error, "job_releases.retire"))?;
    Ok(release_view(&row))
}

/// Withdraw a published release. It leaves the active lists and can no longer be applied.
#[crate::action(
    name = "job_releases.withdraw",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_releases_withdraw(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReleaseWithdrawIn,
) -> Result<ReleaseOut, ActionError> {
    let row = store::organisation::job_release_withdraw_tx(
        &mut *tx,
        ctx.tenant,
        input.id,
        input.version,
        input.reason.as_deref(),
    )
    .await
    .map_err(|error| organisation_error(error, "job_releases.withdraw"))?;
    Ok(release_view(&row))
}

/// Preview the pin conflicts a release would report when applied (read-only, no writes).
///
/// The detector runs inside a `SET TRANSACTION READ ONLY` transaction opened on the pool; the
/// handler's own invocation transaction is untouched until the engine writes its bookkeeping
/// rows. The conflicts are the identical list the publish/bind/run-apply path reports.
#[crate::action(
    name = "job_releases.preview_conflicts",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_releases_preview_conflicts(
    _tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReleasePreviewConflictsIn,
) -> Result<ReleasePreviewConflictsOut, ActionError> {
    let pool = ctx.pool.clone().ok_or_else(ActionError::internal)?;
    let mut tx = store::begin_scoped_read_only(&pool, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, "preview_conflicts: begin the read-only transaction");
            ActionError::internal()
        })?;
    let preview = store::organisation::job_releases_preview_conflicts_tx(
        &mut tx,
        ctx.tenant,
        input.release_id,
    )
    .await
    .map_err(|error| organisation_error(error, "job_releases.preview_conflicts"))?;
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, "preview_conflicts: commit the read-only transaction");
        ActionError::internal()
    })?;
    Ok(ReleasePreviewConflictsOut {
        release_id: preview.release_id.to_string(),
        version: preview.version,
        status: preview.status,
        conflicts: preview
            .conflicts
            .into_iter()
            .map(|conflict| PinConflictOut {
                kind: conflict.kind,
                pin: conflict.pin,
                detail: conflict.detail,
            })
            .collect(),
        read_only: preview.read_only,
    })
}

/// A job's releases, newest first.
#[crate::action(
    name = "job_releases.list",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_releases_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReleaseListIn,
) -> Result<Vec<ReleaseOut>, ActionError> {
    let rows = store::organisation::job_releases_list_tx(&mut *tx, ctx.tenant, input.job_id)
        .await
        .map_err(|error| store_error(error, "job_releases.list"))?;
    Ok(rows.iter().map(release_view).collect())
}

// ── bindings ─────────────────────────────────────────────────────────────────────────────

/// Pin one release to one executor.
#[crate::action(
    name = "job_bindings.create",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_bindings_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BindingCreateIn,
) -> Result<BindingOut, ActionError> {
    let executor_kind = ExecutorKind::parse(input.executor_kind.trim()).map_err(executor_error)?;
    let activation = status_in(input.status.as_deref())?;
    // T16 P5.1: a binding pins a PUBLISHED process, and a derived one only while its source is
    // reviewed. The existence check lives in the store; these are the two facts a binding must
    // never be able to grant by naming a draft or an unreviewed document's output.
    if let Some(process_id) = input.process_id {
        let process = store::process::get_process_tx(&mut *tx, ctx.tenant, process_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, "read the process a binding names");
                ActionError::internal()
            })?
            .ok_or_else(|| ActionError::resource_not_found("process"))?;
        if process.status != "published" {
            return Err(ActionError::new(
                409,
                "process.not_published",
                format!(
                    "the process {} is {}; a binding pins a published version",
                    process.id, process.status
                ),
            ));
        }
        if let Some(source_id) = process.source_asset_id {
            let asset = store::governance::get_asset_tx(&mut *tx, ctx.tenant, source_id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, "read the binding's derived source");
                    ActionError::internal()
                })?
                .ok_or_else(|| {
                    ActionError::new(
                        422,
                        "source.missing",
                        format!("the process was derived from source {source_id}, which no longer exists"),
                    )
                })?;
            if asset.status != conveyor_domain::AssetStatus::Approved {
                return Err(ActionError::new(
                    422,
                    "source.unapproved",
                    format!(
                        "the source {source_id} is {:?}; a binding cannot name a process derived from an unreviewed source",
                        asset.status
                    ),
                ));
            }
        }
    }
    let row = store::organisation::job_binding_create_tx(
        &mut *tx,
        ctx.tenant,
        &store::organisation::NewBinding {
            job_id: input.job_id,
            release_id: input.release_id,
            executor_kind,
            process_id: input.process_id,
            capability_agent_id: input.capability_agent_id,
            capability_id: input.capability_id,
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
            // v1-p44-2: a binding is never born live. The default create opens the activation
            // gate below and an approved decision is the only thing that flips this draft to
            // `active`; an explicit draft create writes no gate because nothing is activated.
            status: BindingStatus::Draft,
        },
        &Registry::builtin(),
    )
    .await
    .map_err(|error| organisation_error(error, "job_bindings.create"))?;
    if activation == BindingActivation::Gated {
        open_binding_activation_gate(&mut *tx, &ctx, &row).await?;
    }
    Ok(binding_view(&row))
}

/// Open the gate that authorises `row` going live (v1-p44-2, SPEC_V2 §4.4).
///
/// The binding id travels in `meta.job_binding_id` — the only reader is
/// [`apply_binding_gate_effect_tx`], in the decision's transaction. `requested_by` is the
/// authenticated person and never a machine identity: §5.4's requester exclusion is what stops
/// the one `organisation:write` holder approving their own activation.
async fn open_binding_activation_gate(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    row: &store::organisation::BindingRow,
) -> Result<(), ActionError> {
    let mut gate = store::approval::NewApproval::new(BINDING_GATE, BINDING_GATE_KIND);
    gate.requested_by = (ctx.actor_kind == "user").then_some(ctx.actor_id);
    gate.meta = serde_json::json!({
        "job_binding_id": row.id.to_string(),
        "job_id": row.job_id.to_string(),
        "release_id": row.release_id.to_string(),
        "release_hash": row.release_hash,
        "executor_kind": row.executor_kind,
        "description": format!(
            "Activate job binding {} — {} on release {}",
            row.id, row.executor_kind, row.release_hash
        ),
    });
    store::approval::insert_approval_tx(conn, ctx.tenant, &gate)
        .await
        .map(|_| ())
        .map_err(|error| {
            tracing::error!(%error, binding = %row.id, "open the job binding activation gate");
            ActionError::internal()
        })
}

/// Apply an approved `job_binding` gate: the binding it names flips `draft → active`.
///
/// Runs inside `approvals.decide`'s transaction, so a failed flip rolls the decision back. A
/// rejection writes nothing here and the binding stays draft — a run pinning it is still refused
/// `409 job_binding_stale`. Retirement wins: a decision that lands after the binding was retired
/// does not resurrect it.
pub(crate) async fn apply_binding_gate_effect_tx(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    record: &store::approval::ApprovalRecord,
) -> Result<(), ActionError> {
    if record.approval.kind != BINDING_GATE_KIND {
        return Ok(());
    }
    let Some(binding_id) = record
        .meta
        .get("job_binding_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
    else {
        tracing::error!(
            approval = %record.approval.id,
            "an approved job_binding gate names no binding"
        );
        return Err(ActionError::new(
            422,
            "gate_incomplete",
            "the job_binding gate names no binding",
        ));
    };
    // ADR 0028: a bound, authority-bearing agent left on the generic prompt is an unexplained
    // authority, so the binding's review refuses it. The check runs in the decision's transaction:
    // a refusal rolls the approval back, and the binding stays draft.
    let binding = store::organisation::job_binding_get_tx(conn, tenant, binding_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, binding = %binding_id, "read the binding a gate activates");
            ActionError::internal()
        })?;
    let gaps = store::organisation::role_prompt_gaps_tx(conn, tenant, &binding)
        .await
        .map_err(|error| {
            tracing::error!(%error, binding = %binding_id, "read the binding's role prompt");
            ActionError::internal()
        })?;
    if !gaps.is_empty() {
        return Err(ActionError::new(
            422,
            "role_prompt_missing",
            format!(
                "the binding's role is authority-bearing and its executor agents carry no role text: {}",
                gaps.join(", ")
            ),
        ));
    }
    store::organisation::job_binding_activate_tx(conn, tenant, binding_id)
        .await
        .map(|_| ())
        .map_err(|error| {
            tracing::error!(
                %error,
                approval = %record.approval.id,
                binding = %binding_id,
                "activate the job binding an approved gate names"
            );
            ActionError::internal()
        })
}

/// Open the gate that authorises `row` going live (v1-w1a-4, SPEC_V2 §4.3).
///
/// The job id travels in `meta.job_id` — the only reader is
/// [`apply_job_activation_gate_effect_tx`], in the decision's transaction. `requested_by` is the
/// authenticated person and never a machine identity: §5.4's requester exclusion is what stops
/// the one `organisation:write` holder approving their own activation.
async fn open_job_activation_gate(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    row: &store::organisation::JobRow,
) -> Result<(), ActionError> {
    let mut gate = store::approval::NewApproval::new(JOB_ACTIVATION_GATE, JOB_ACTIVATION_GATE_KIND);
    gate.requested_by = (ctx.actor_kind == "user").then_some(ctx.actor_id);
    gate.meta = serde_json::json!({
        "job_id": row.id.to_string(),
        "job_key": row.job_key.clone(),
        "description": format!("Activate job {} — {}", row.job_key, row.title),
    });
    store::approval::insert_approval_tx(conn, ctx.tenant, &gate)
        .await
        .map(|_| ())
        .map_err(|error| {
            tracing::error!(%error, job = %row.id, "open the job activation gate");
            ActionError::internal()
        })
}

/// Apply an approved `job_activation` gate: the job it names flips `draft → active`.
///
/// Runs inside `approvals.decide`'s transaction, so a failed flip rolls the decision back. A
/// rejection writes nothing here and the job stays draft, where publish and bind refuse it
/// `409 job_not_live`. A decision that lands after the job left draft activates nothing;
/// retirement is terminal, so the refusal is swallowed and the decision stands.
pub(crate) async fn apply_job_activation_gate_effect_tx(
    conn: &mut PgConnection,
    tenant: conveyor_domain::TenantId,
    record: &store::approval::ApprovalRecord,
) -> Result<(), ActionError> {
    if record.approval.kind != JOB_ACTIVATION_GATE_KIND {
        return Ok(());
    }
    let Some(job_id) = record
        .meta
        .get("job_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
    else {
        tracing::error!(
            approval = %record.approval.id,
            "an approved job_activation gate names no job"
        );
        return Err(ActionError::new(
            422,
            "gate_incomplete",
            "the job_activation gate names no job",
        ));
    };
    match store::organisation::job_activate_tx(conn, tenant, job_id).await {
        Ok(_) => Ok(()),
        Err(OrganisationStoreError::JobNotDraft { status }) => {
            tracing::info!(
                job = %job_id,
                %status,
                "activation no longer applies; the job left draft"
            );
            Ok(())
        }
        Err(error) => {
            tracing::error!(
                %error,
                approval = %record.approval.id,
                job = %job_id,
                "activate the job an approved gate names"
            );
            Err(ActionError::internal())
        }
    }
}

/// Retire a binding; new runs naming it are refused `409 job_binding_stale`.
#[crate::action(
    name = "job_bindings.retire",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_bindings_retire(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BindingRetireIn,
) -> Result<BindingOut, ActionError> {
    let row =
        store::organisation::job_binding_retire_tx(&mut *tx, ctx.tenant, input.id, input.version)
            .await
            .map_err(|error| organisation_error(error, "job_bindings.retire"))?;
    Ok(binding_view(&row))
}

/// Read one binding.
#[crate::action(
    name = "job_bindings.get",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_bindings_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: OrganisationIdIn,
) -> Result<BindingOut, ActionError> {
    let row = store::organisation::job_binding_get_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| organisation_error(error, "job_bindings.get"))?;
    // P2: a retired row reads as 404 on get; history stays in the database.
    if row.status == "retired" {
        return Err(ActionError::resource_not_found("such binding"));
    }
    Ok(binding_view(&row))
}

/// A job's bindings, newest first.
#[crate::action(
    name = "job_bindings.list",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_bindings_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: BindingListIn,
) -> Result<Vec<BindingOut>, ActionError> {
    let rows = store::organisation::job_bindings_list_tx(&mut *tx, ctx.tenant, input.job_id)
        .await
        .map_err(|error| store_error(error, "job_bindings.list"))?;
    Ok(rows.iter().map(binding_view).collect())
}

/// Resolve a development role name to its newest active job binding, or refuse it by name.
///
/// ARMP1.2 / #3327: a role is a `job_catalogue.job_key`. An unknown role, and a known role
/// with no active binding, both refuse `422 role_binding_missing` naming the role; a retired
/// binding is ignored. The read writes no row.
#[crate::action(
    name = "job_bindings.resolve",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_bindings_resolve(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RoleResolutionIn,
) -> Result<RoleResolutionOut, ActionError> {
    let role = input.role.trim();
    if role.is_empty() {
        return Err(invalid(
            "role",
            "required",
            "the role name must not be blank",
        ));
    }
    let known = store::organisation::job_key_exists_tx(&mut *tx, ctx.tenant, role)
        .await
        .map_err(|error| store_error(error, "job_bindings.resolve"))?;
    if !known {
        return Err(ActionError::new(
            422,
            "role_binding_missing",
            format!(
                "unknown role {role:?}: no job exists for this key in the tenant's job catalogue"
            ),
        ));
    }
    let binding_id = store::meetings::active_role_binding_tx(&mut *tx, ctx.tenant, role)
        .await
        .map_err(|error| store_error(error, "job_bindings.resolve"))?
        .ok_or_else(|| {
            ActionError::new(
                422,
                "role_binding_missing",
                format!(
                    "no active job binding exists for the role {role:?}; staff the role before \
                     resolving it"
                ),
            )
        })?;
    let row = store::organisation::job_binding_get_tx(&mut *tx, ctx.tenant, binding_id)
        .await
        .map_err(|error| organisation_error(error, "job_bindings.resolve"))?;
    Ok(RoleResolutionOut {
        id: row.id.to_string(),
        role: role.to_owned(),
        job_id: row.job_id.to_string(),
        release_id: row.release_id.to_string(),
        release_hash: row.release_hash.clone(),
        executor_kind: row.executor_kind.clone(),
        status: row.status.clone(),
        process_id: row.process_id.map(|id| id.to_string()),
        capability_agent_id: row.capability_agent_id.map(|id| id.to_string()),
        capability_id: row.capability_id.map(|id| id.to_string()),
        meta: row.meta.clone(),
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

// ── job authorities ──────────────────────────────────────────────────────────────────────

/// The five §6.7 meta-role columns, in SPEC order.
const META_ROLES: [&str; 5] = ["pm", "coach", "kata", "delivery", "ops"];

/// `job_authorities.get`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct JobAuthoritiesGetIn {
    /// The §6.7 meta-role whose stored overrides are returned.
    #[schemars(extend("enum" = ["pm", "coach", "kata", "delivery", "ops"]))]
    pub meta_role: String,
}

/// `job_authorities.set`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct JobAuthoritySetIn {
    /// The §6.7 meta-role column.
    pub meta_role: String,
    /// The action's registry name (`coach.remedy`).
    pub action: String,
    /// `true` grants the action; `false` revokes it.
    pub allowed: bool,
}

/// One stored override.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct JobAuthorityOut {
    /// The §6.7 meta-role.
    pub meta_role: String,
    /// The action's registry name.
    pub action: String,
    /// The tenant's decision.
    pub allowed: bool,
    /// The principal that wrote the decision, for audit.
    pub updated_by: Option<String>,
    /// When the decision was last written.
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// One effective cell of the matrix: what a screen renders as "granted / not granted, and why".
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct JobAuthorityCellOut {
    /// The §6.7 meta-role.
    pub meta_role: String,
    /// The action's registry name.
    pub action: String,
    /// Whether the role may call the action.
    pub allowed: bool,
    /// `stored` when a tenant row decided the cell; else `compiled_default`.
    pub source: String,
}

/// The matrix a screen renders.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct JobAuthoritiesOut {
    /// The role whose overrides are listed.
    pub meta_role: String,
    /// Every override the tenant stored for `meta_role`.
    pub overrides: Vec<JobAuthorityOut>,
    /// The five roles' effective cells over the matrix's bounded action list.
    pub effective: Vec<JobAuthorityCellOut>,
}

fn job_authority_view(row: &store::job_authority::JobAuthority) -> JobAuthorityOut {
    JobAuthorityOut {
        meta_role: row.meta_role.clone(),
        action: row.action.clone(),
        allowed: row.allowed,
        updated_by: row.updated_by.clone(),
        updated_at: row.updated_at,
    }
}

/// Trim and validate a caller-named meta-role against the five §6.7 columns.
fn known_meta_role(raw: &str) -> Result<&'static str, ActionError> {
    let role = raw.trim();
    META_ROLES
        .iter()
        .copied()
        .find(|known| *known == role)
        .ok_or_else(|| {
            invalid(
                "meta_role",
                "unknown_meta_role",
                format!("{role:?} is not one of: {}", META_ROLES.join(", ")),
            )
        })
}

/// Trim and validate a caller-named action against the compiled registry.
fn known_action(raw: &str) -> Result<&'static str, ActionError> {
    let action = raw.trim();
    crate::registry()
        .get(action)
        .map(|spec| spec.static_name())
        .ok_or_else(|| {
            invalid(
                "action",
                "unknown_action",
                format!("{action:?} is not a registered action"),
            )
        })
}

/// The bounded action list the matrix speaks about: the five families a meta-role owns, the
/// four cross-family verbs §6.7 names, plus every action the tenant stored a decision for.
///
/// Derived from the registry, so it can never name an action this build does not serve; a
/// stored decision for an action outside the families is still shown, because a matrix that
/// hid a tenant's own grant would lie.
fn matrix_actions(stored: &[store::job_authority::JobAuthority]) -> Vec<&'static str> {
    let mut actions: Vec<&'static str> = crate::registry()
        .names()
        .into_iter()
        .filter(|name| {
            name.starts_with("pm.")
                || name.starts_with("projects.")
                || name.starts_with("kata.")
                || name.starts_with("coach.")
                || name.starts_with("ops.")
                || matches!(
                    *name,
                    "cards.create" | "cards.move" | "job_bindings.create" | "job_bindings.retire"
                )
        })
        .collect();
    for row in stored {
        if let Some(spec) = crate::registry().get(row.action.as_str())
            && !actions.contains(&spec.static_name())
        {
            actions.push(spec.static_name());
        }
    }
    actions.sort_unstable();
    actions
}

/// A store refusal from the authority matrix is a database failure; the run-bound refusals
/// (`Forbidden`, `RunNotFound`) belong to `enforce_run_tx` and cannot arise here.
fn job_authority_error(
    error: store::job_authority::JobAuthorityError,
    action: &str,
) -> ActionError {
    match error {
        store::job_authority::JobAuthorityError::Database(error) => store_error(error, action),
        other => {
            tracing::error!(%other, action, "job authority store refusal");
            ActionError::internal()
        }
    }
}

/// Read the tenant's meta-role × action matrix.
///
/// The stored overrides are the queried role's rows; the effective matrix is the five §6.7
/// roles over [`matrix_actions`], each cell attributed to its stored row, the compiled §6.7
/// cell, or `ungoverned` (an action the matrix does not name, left to the RBAC scope check).
/// Read-only: `effect = "read"`, no audit event.
#[crate::action(
    name = "job_authorities.get",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_authorities_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: JobAuthoritiesGetIn,
) -> Result<JobAuthoritiesOut, ActionError> {
    let meta_role = known_meta_role(&input.meta_role)?;
    let rows = store::job_authority::list(&mut *tx, ctx.tenant)
        .await
        .map_err(|error| job_authority_error(error, "job_authorities.get"))?;
    let actions = matrix_actions(&rows);
    let stored: std::collections::HashMap<(String, String), bool> = rows
        .iter()
        .map(|row| ((row.meta_role.clone(), row.action.clone()), row.allowed))
        .collect();
    let overrides: Vec<JobAuthorityOut> = rows
        .iter()
        .filter(|row| row.meta_role == meta_role)
        .map(job_authority_view)
        .collect();
    let mut effective = Vec::with_capacity(META_ROLES.len() * actions.len());
    for role in META_ROLES {
        for action in &actions {
            let stored_allowed = stored
                .get(&(role.to_owned(), (*action).to_owned()))
                .copied();
            // A stored row wins. An absent row is the compiled §6.7 cell when the matrix governs
            // this action; an ungoverned action is allowed and left to the RBAC scope check.
            let (allowed, source) = match stored_allowed {
                Some(allowed) => (allowed, "stored"),
                None => match store::job_authority::compiled_default(role, action) {
                    Some(allowed) => (allowed, "compiled_default"),
                    None => (true, "ungoverned"),
                },
            };
            effective.push(JobAuthorityCellOut {
                meta_role: role.to_owned(),
                action: (*action).to_owned(),
                allowed,
                source: source.to_owned(),
            });
        }
    }
    Ok(JobAuthoritiesOut {
        meta_role: meta_role.to_owned(),
        overrides,
        effective,
    })
}

/// Change one cell of the tenant's meta-role × action matrix.
///
/// This is the only write that can widen [`store::job_authority::compiled_default`]; the
/// module's governance-write convention applies (`effect = "write"`, no approval gate, the
/// same as `job_bindings.*`). An unknown role or action is a `422`, never a stored typo.
#[crate::action(
    name = "job_authorities.set",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn job_authorities_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: JobAuthoritySetIn,
) -> Result<JobAuthorityOut, ActionError> {
    let meta_role = known_meta_role(&input.meta_role)?;
    let action = known_action(&input.action)?;
    let updated_by = ctx.actor_id.to_string();
    let row = store::job_authority::set(
        &mut *tx,
        ctx.tenant,
        meta_role,
        action,
        input.allowed,
        &updated_by,
    )
    .await
    .map_err(|error| job_authority_error(error, "job_authorities.set"))?;
    Ok(job_authority_view(&row))
}
// ── knowledge layers (SPEC_V2 §4.1) ──────────────────────────────────────────────────────

/// `organisation_layers.set`'s input: one release knowledge layer by level and scope.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LayerSetIn {
    /// `base | industry | department_archetype | department | job`.
    pub level: String,
    /// The industry scope, for `industry`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub industry_id: Option<Uuid>,
    /// The department scope, for `department_archetype` and `department`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub department_id: Option<Uuid>,
    /// The job scope, for `job`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_id: Option<Uuid>,
    /// The knowledge kind.
    pub kind: String,
    /// The value this layer sets; omitted when the row only declares the kind required.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
    /// Whether the kind is required from this layer downward.
    #[serde(default)]
    pub required: bool,
}

/// `organisation_layers.list`'s input.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct LayerListIn {
    /// Only this level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    /// Only rows scoped to this industry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub industry_id: Option<Uuid>,
    /// Only rows scoped to this department.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub department_id: Option<Uuid>,
    /// Only rows scoped to this job.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_id: Option<Uuid>,
}

/// One knowledge-layer row.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct LayerOut {
    /// The row id.
    pub id: String,
    /// `base | industry | department_archetype | department | job`.
    pub level: String,
    /// The industry scope.
    pub industry_id: Option<String>,
    /// The department scope.
    pub department_id: Option<String>,
    /// The job scope.
    pub job_id: Option<String>,
    /// The knowledge kind.
    pub kind: String,
    /// The value, when the row sets one.
    pub value: Option<Value>,
    /// Whether the layer requires the kind.
    pub required: bool,
    /// The row's bookkeeping version.
    pub version: i64,
    /// Creation time.
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Last write.
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

fn layer_view(row: &store::organisation::LayerRow) -> LayerOut {
    LayerOut {
        id: row.id.to_string(),
        level: row.level.clone(),
        industry_id: row.industry_id.map(|id| id.to_string()),
        department_id: row.department_id.map(|id| id.to_string()),
        job_id: row.job_id.map(|id| id.to_string()),
        kind: row.kind.clone(),
        value: row.value.clone(),
        required: row.required,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

/// The kind grammar the table's CHECK enforces, refused here as a typed `422`.
fn valid_layer_kind(kind: &str) -> bool {
    let mut bytes = kind.bytes();
    match bytes.next() {
        Some(first) if first.is_ascii_lowercase() => {}
        _ => return false,
    }
    kind.len() <= 64
        && bytes.all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'.' | b'-')
        })
}

/// Author one release knowledge layer; the release compiler reads them on publish.
#[crate::action(
    name = "organisation_layers.set",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn organisation_layers_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: LayerSetIn,
) -> Result<LayerOut, ActionError> {
    let level = input.level.trim();
    if !store::organisation::LAYER_LEVELS.contains(&level) {
        return Err(invalid(
            "level",
            "invalid_layer",
            "level must be base, industry, department_archetype, department or job",
        ));
    }
    let scope_ok = match level {
        "base" => {
            input.industry_id.is_none() && input.department_id.is_none() && input.job_id.is_none()
        }
        "industry" => {
            input.industry_id.is_some() && input.department_id.is_none() && input.job_id.is_none()
        }
        "department_archetype" | "department" => {
            input.industry_id.is_none() && input.department_id.is_some() && input.job_id.is_none()
        }
        "job" => {
            input.industry_id.is_none() && input.department_id.is_none() && input.job_id.is_some()
        }
        _ => false,
    };
    if !scope_ok {
        return Err(invalid(
            "level",
            "invalid_layer_scope",
            "the scope id must match the level, and no other scope may be set",
        ));
    }
    if !valid_layer_kind(input.kind.trim()) {
        return Err(invalid(
            "kind",
            "invalid_value",
            "a kind is lower-case ASCII letters, digits, underscore, dot or dash, starting with a letter",
        ));
    }
    if input.value.is_none() && !input.required {
        return Err(invalid(
            "value",
            "empty_layer",
            "a layer must set a value or require the kind",
        ));
    }
    let row = store::organisation::set_layer_tx(
        &mut *tx,
        ctx.tenant,
        &store::organisation::LayerSet {
            level: level.to_owned(),
            industry_id: input.industry_id,
            department_id: input.department_id,
            job_id: input.job_id,
            kind: input.kind.trim().to_owned(),
            value: input.value,
            required: input.required,
        },
    )
    .await
    .map_err(|error| organisation_error(error, "organisation_layers.set"))?;
    Ok(layer_view(&row))
}

/// The tenant's release knowledge layers, narrowed by level and scope.
#[crate::action(
    name = "organisation_layers.list",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn organisation_layers_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: LayerListIn,
) -> Result<Vec<LayerOut>, ActionError> {
    let rows = store::organisation::layers_list_tx(
        &mut *tx,
        ctx.tenant,
        input.level.as_deref(),
        input.industry_id,
        input.department_id,
        input.job_id,
    )
    .await
    .map_err(|error| store_error(error, "organisation_layers.list"))?;
    Ok(rows.iter().map(layer_view).collect())
}

// ── programme-definition governance jobs (ADR 0043 / A4 gap, conveyor#3835) ────────────────

/// One programme-definition job in `programme_definition_jobs.set`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeDefinitionJobIn {
    /// Stable job key (`^[a-z][a-z0-9_]{1,63}$`).
    pub key: String,
    /// Display title.
    pub title: String,
    /// The job family.
    #[serde(default)]
    pub family: String,
}

/// `programme_definition_jobs.set` — record the programme-definition governance jobs.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeDefinitionJobsSetIn {
    /// The jobs to record; each is upserted by its key in the `programme_governance` industry.
    pub jobs: Vec<ProgrammeDefinitionJobIn>,
}

/// One programme-definition governance job as `programme_definition_jobs.set` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeDefinitionJobOut {
    /// Row id.
    pub id: String,
    /// Stable job key.
    pub key: String,
    /// The industry (`programme_governance`).
    pub industry_id: String,
    /// The job family.
    pub family: String,
    /// Display title.
    pub title: String,
    /// `active`.
    pub status: String,
    /// The row version.
    pub version: i64,
}

fn valid_programme_job_key(raw: &str) -> bool {
    let mut chars = raw.chars();
    match chars.next() {
        Some(first) if first.is_ascii_lowercase() => {}
        _ => return false,
    }
    (2..=64).contains(&raw.len())
        && chars.all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
        })
}

/// Record the programme-definition governance jobs (idempotent upsert by key).
#[crate::action(
    name = "programme_definition_jobs.set",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn programme_definition_jobs_set(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProgrammeDefinitionJobsSetIn,
) -> Result<Vec<ProgrammeDefinitionJobOut>, ActionError> {
    if input.jobs.is_empty() {
        return Err(invalid(
            "jobs",
            "required",
            "at least one programme-definition job is required",
        ));
    }
    let mut jobs: Vec<store::work_package_lineage::ProgrammeDefinitionJob> =
        Vec::with_capacity(input.jobs.len());
    for job in &input.jobs {
        let key = job.key.trim();
        let title = job.title.trim();
        let family = job.family.trim();
        if key.is_empty() {
            return Err(invalid("jobs", "required", "a job key must not be empty"));
        }
        if !valid_programme_job_key(key) {
            return Err(invalid(
                "jobs",
                "invalid_key",
                format!("job key {key:?} must match ^[a-z][a-z0-9_]{{1,63}}$"),
            ));
        }
        if title.is_empty() {
            return Err(invalid("jobs", "required", "a job title must not be empty"));
        }
        if jobs.iter().any(|existing| existing.key == key) {
            return Err(invalid(
                "jobs",
                "duplicate_job",
                format!("job key {key:?} is named more than once"),
            ));
        }
        jobs.push(store::work_package_lineage::ProgrammeDefinitionJob {
            key: key.to_owned(),
            title: title.to_owned(),
            family: family.to_owned(),
        });
    }
    let rows =
        store::work_package_lineage::programme_definition_jobs_set_tx(&mut *tx, ctx.tenant, &jobs)
            .await
            .map_err(|error| store_error(error, ctx.action))?;
    Ok(rows
        .iter()
        .map(|row| ProgrammeDefinitionJobOut {
            id: row.id.to_string(),
            key: row.job_key.clone(),
            industry_id: row.industry_id.to_string(),
            family: row.family.clone(),
            title: row.title.clone(),
            status: row.status.clone(),
            version: row.version,
        })
        .collect())
}

// ── the §10.4 named job verbs (#2318) ───────────────────────────────────────────────────────
//
// §10.4's organisation row names `jobs.create|update|release|retire`. The catalogue's
// implementation is the `job_catalogue.*` and `job_releases.*` surface above; these four actions
// carry the spec's names over the same store functions — one store, one gate path, never a
// second catalogue. Owner decision on #1416 (2026-12-03): build `jobs.*` over `job_catalogue`;
// the spec stays as written.

/// `jobs.create` — a draft catalogue position with its ordered placement, over
/// `job_catalogue.create`'s store function.
#[crate::action(
    name = "jobs.create",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn jobs_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: JobCreateIn,
) -> Result<JobOut, ActionError> {
    job_catalogue_create(tx, ctx, input).await
}

/// `jobs.update` — the mutable half under the caller's version; `status: "active"` opens the
/// same `job_activation` gate `job_catalogue.update` opens.
#[crate::action(
    name = "jobs.update",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn jobs_update(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: JobUpdateIn,
) -> Result<JobOut, ActionError> {
    job_catalogue_update(tx, ctx, input).await
}

/// `jobs.release` — compile and publish the job's current definition through
/// `job_releases.publish`'s store path; the release is immutable and hash-pinned.
#[crate::action(
    name = "jobs.release",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn jobs_release(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ReleasePublishIn,
) -> Result<ReleaseOut, ActionError> {
    job_releases_publish(tx, ctx, input).await
}

/// `jobs.retire` — retire a catalogue position under the caller's version.
#[crate::action(
    name = "jobs.retire",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn jobs_retire(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: JobRetireIn,
) -> Result<JobOut, ActionError> {
    job_catalogue_retire(tx, ctx, input).await
}
