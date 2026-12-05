#![forbid(unsafe_code)]
//! The portfolio action surface's request and response documents (S08 Part A).
//!
//! Every type derives `serde` **and** `schemars::JsonSchema` from the same fields, so the
//! input validator, the OpenAPI operation and the MCP tool cannot disagree (S04 §5.1).
//! Inputs are writable columns only — never `tenant_id` — and every output carries the row
//! plus its `version`, which is the `ETag` (S08 §5.2).
//!
//! The shared envelopes are CONTRACT §6's and are re-exported, never re-specified: [`PageIn`]
//! / [`Page`] from [`crate::views`], [`IdIn`] from the board surface that first shipped it.
//!
//! Ids on the wire are strings (an output document is a representation); ids in an input are
//! `Uuid`, so a malformed id is a schema error at the edge rather than a string the store has
//! to parse.
//!
//! **`project_id` is a create-time field on every family.** It is absent from the four
//! update inputs: a row that moves project is a delete and a create, so a parent never
//! changes underneath an `If-Match`.

use chrono::{DateTime, NaiveDate, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

pub use crate::board::views::IdIn;
pub use crate::views::{Page, PageIn};

// ── programmes ──────────────────────────────────────────────────────────────────────────

/// `programmes.create` — the fields a new programme may carry.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeCreateIn {
    /// The display name; unique per tenant.
    pub name: String,
    /// The status; `active` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The accountable user, resolved under the caller's tenant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_user_id: Option<Uuid>,
    /// The portfolio to place the programme in; absent means the tenant's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portfolio_id: Option<Uuid>,
    /// The programme's shared values and locked keys; `{}` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_config: Option<Value>,
}

/// `programmes.update` — the editable fields. `If-Match` is the precondition, never a body
/// field, and an absent field is left alone.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeUpdateIn {
    /// The programme to edit, resolved under the caller's tenant.
    pub id: Uuid,
    /// The new display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The new status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The new accountable user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_user_id: Option<Uuid>,
    /// The portfolio to move the programme (and its projects) to; absent leaves it in place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portfolio_id: Option<Uuid>,
    /// The new shared configuration; absent leaves the column unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_config: Option<Value>,
}

/// `programmes.list` — no filters; the shared page envelope only.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeListIn {
    /// The shared pagination envelope (cursor + limit).
    #[serde(flatten)]
    pub page: PageIn,
}

/// One programme as every `programmes.*` action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeOut {
    /// The programme id.
    pub id: String,
    /// The first-class portfolio this programme belongs to (D78).
    pub portfolio_id: String,
    /// The display name.
    pub name: String,
    /// The status.
    pub status: String,
    /// The accountable user, when one is recorded.
    pub owner_user_id: Option<String>,
    /// The programme's shared values and locked keys.
    pub shared_config: Value,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the programme was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

// ── programme streams, membership and the matrix (T10; issue #1592) ─────────────────────

/// `programmes.stream_create` — a stream of one programme.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StreamCreateIn {
    /// The owning programme.
    pub programme_id: Uuid,
    /// The stable code within the programme.
    pub code: String,
    /// The display title.
    pub title: String,
    /// The owning job, resolved under the caller's tenant.
    pub owner_job_id: Uuid,
}

/// `programmes.stream_list` — the programme whose streams are listed.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StreamListIn {
    /// The owning programme.
    pub programme_id: Uuid,
}

/// One stream as every `programmes.stream_*` action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StreamOut {
    /// The stream id.
    pub id: String,
    /// The owning programme.
    pub programme_id: String,
    /// The stable code within the programme.
    pub code: String,
    /// The display title.
    pub title: String,
    /// The owning job.
    pub owner_job_id: String,
    /// `active | retired`.
    pub status: String,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the stream was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

/// `programmes.stream_retire` — the stream to retire.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StreamRetireIn {
    /// The stream to retire.
    pub id: Uuid,
}

/// `programmes.stream_assign` — a project joins a stream of its own programme.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StreamAssignIn {
    /// The member project.
    pub project_id: Uuid,
    /// The stream.
    pub stream_id: Uuid,
}

/// `programmes.tranche_assign` — a project joins a tranche of its own programme.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheAssignIn {
    /// The member project.
    pub project_id: Uuid,
    /// The tranche.
    pub tranche_id: Uuid,
}

/// One membership as the assign actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MembershipOut {
    /// The membership id.
    pub id: String,
    /// `stream | tranche`.
    pub kind: String,
    /// The member project.
    pub project_id: String,
    /// The stream or tranche id.
    pub target_id: String,
    /// When the membership began.
    pub joined_on: NaiveDate,
    /// When it ended; absent while active.
    pub left_on: Option<NaiveDate>,
}

/// `programmes.stream_matrix` — the programme whose matrix is read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StreamMatrixIn {
    /// The programme whose matrix is read.
    pub programme_id: Uuid,
}

/// The stream × tranche matrix of one programme.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StreamMatrixOut {
    /// The programme.
    pub programme_id: String,
    /// Every live tranche number, ascending.
    pub tranches: Vec<i32>,
    /// Every stream, with one cell per tranche.
    pub streams: Vec<MatrixStreamOut>,
    /// Projects that cannot be placed in a cell.
    pub unassigned: Vec<UnassignedProjectOut>,
}

/// One stream's row of the matrix.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MatrixStreamOut {
    /// The stream id.
    pub id: String,
    /// The stable code.
    pub code: String,
    /// The title.
    pub title: String,
    /// `active | retired`.
    pub status: String,
    /// One cell per tranche number, in `tranches` order.
    pub cells: Vec<MatrixCellOut>,
}

/// One stream × tranche cell.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MatrixCellOut {
    /// The tranche number.
    pub tranche: i32,
    /// The projects in the cell.
    pub projects: Vec<MatrixProjectOut>,
}

/// One project in a matrix cell.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MatrixProjectOut {
    /// The project id.
    pub id: String,
    /// The project key.
    pub key: String,
    /// The project name.
    pub name: String,
}

/// One project that is not in a cell.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct UnassignedProjectOut {
    /// The project id.
    pub id: String,
    /// The project key.
    pub key: String,
    /// The project name.
    pub name: String,
    /// Which membership is missing: `stream`, `tranche`, or both.
    pub missing: Vec<String>,
}

// ── portfolios (D78) ─────────────────────────────────────────────────────────────────────

/// `portfolios.create` — the fields a new first-class portfolio may carry.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioCreateIn {
    /// The tenant-unique key.
    pub key: String,
    /// The display name; unique per tenant.
    pub name: String,
    /// `active | paused | closed`; `active` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The accountable user, resolved under the caller's tenant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_user_id: Option<Uuid>,
    /// Free metadata; `{}` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `portfolios.update` — the editable fields. `If-Match` is the precondition; an absent field is
/// left alone and the key is immutable identity.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioUpdateIn {
    /// The portfolio to edit, resolved under the caller's tenant.
    pub id: Uuid,
    /// The new display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The new status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The new accountable user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_user_id: Option<Uuid>,
    /// The new metadata; absent leaves the column unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `portfolios.list` — the shared page envelope only.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioListIn {
    /// The shared pagination envelope (cursor + limit).
    #[serde(flatten)]
    pub page: PageIn,
}

/// One first-class portfolio as every `portfolios.*` action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioOut {
    /// The portfolio id.
    pub id: String,
    /// The tenant-unique key.
    pub key: String,
    /// The display name.
    pub name: String,
    /// `active | paused | closed`.
    pub status: String,
    /// The accountable user, when one is recorded.
    pub owner_user_id: Option<String>,
    /// Free metadata.
    pub meta: Value,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the portfolio was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

// ── stakeholders ────────────────────────────────────────────────────────────────────────

/// `stakeholders.create` — the stakeholder and the project they belong to.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct StakeholderCreateIn {
    /// The owning project, resolved under the caller's tenant.
    pub project_id: Uuid,
    /// The linked `app_user`, when the stakeholder has an account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<Uuid>,
    /// The display name.
    pub name: String,
    /// The contact email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Their role on the project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// `stakeholders.update` — the editable fields. `project_id` is not one of them.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct StakeholderUpdateIn {
    /// The stakeholder to edit, resolved under the caller's tenant.
    pub id: Uuid,
    /// The new linked user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<Uuid>,
    /// The new display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The new contact email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The new role.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// `stakeholders.list` — the project filter plus the shared page envelope.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct StakeholderListIn {
    /// Only stakeholders of this project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<Uuid>,
    /// The shared pagination envelope.
    #[serde(flatten)]
    pub page: PageIn,
}

/// One stakeholder as every `stakeholders.*` action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StakeholderOut {
    /// The row id.
    pub id: String,
    /// The owning project.
    pub project_id: String,
    /// The linked `app_user`, when the stakeholder has an account.
    pub user_id: Option<String>,
    /// The display name.
    pub name: String,
    /// The contact email.
    pub email: Option<String>,
    /// Their role on the project.
    pub role: String,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the stakeholder was recorded.
    pub created_at: DateTime<Utc>,
    /// When the row last changed.
    pub updated_at: DateTime<Utc>,
}

// ── programme baselines ─────────────────────────────────────────────────────────────────

/// `programmes.baseline` — the programme and the trio kind to freeze.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeBaselineTakeIn {
    /// The programme to baseline, resolved under the caller's tenant.
    pub programme_id: Uuid,
    /// `management | governance | boundary`.
    pub kind: String,
}

/// `programmes.baseline_approve` — the baseline to approve.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeBaselineApproveIn {
    /// The baseline to approve, resolved under the caller's tenant.
    pub baseline_id: Uuid,
}

/// `programmes.baselines_list` — the programme whose baselines are read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeBaselineListIn {
    /// The programme whose baselines are read.
    pub programme_id: Uuid,
}

/// One programme baseline as the `programmes.baseline*` actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeBaselineOut {
    /// The row id.
    pub id: String,
    /// The programme the baseline belongs to.
    pub programme_id: String,
    /// `management | governance | boundary`.
    pub kind: String,
    /// The frozen snapshot: the programme, its tranches and its projects.
    pub snapshot: Value,
    /// When it was taken.
    pub taken_at: DateTime<Utc>,
    /// Who took it.
    pub taken_by: String,
    /// Who approved it, when a distinct approver has.
    pub approved_by: Option<String>,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the baseline was taken.
    pub created_at: DateTime<Utc>,
}

// ── the programme refresh ───────────────────────────────────────────────────────────────

/// `programmes.refresh` input: the embedded buildout document takes no parameters.
///
/// The call re-applies the image's `seed/programme.json` to the caller's tenant. It is not a
/// function of any tenant input, so the schema is empty and an unknown member is refused.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProgrammeRefreshIn {}

/// What one refresh applied: the programme row plus its projects and any board it created.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeRefreshOut {
    /// Rows inserted.
    pub created: i64,
    /// Rows whose content changed.
    pub updated: i64,
    /// Rows already at the seeded content.
    pub skipped: i64,
    /// Boards created for a seeded project that had none.
    pub boards_created: i64,
}
