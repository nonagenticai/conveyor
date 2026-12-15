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
    /// The value stream to place the programme in; absent means the portfolio's `default`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_stream_id: Option<Uuid>,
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
    /// The value stream to move the programme to; absent leaves it in place (and moves it to
    /// the new portfolio's `default` when the portfolio changes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_stream_id: Option<Uuid>,
    /// The new shared configuration; absent leaves the column unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_config: Option<Value>,
}

/// `programme_config.get` — one programme's shared configuration, by id.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeConfigIn {
    /// The programme, resolved under the caller's tenant.
    pub id: Uuid,
}

/// `programme_config.set` — the replacement document under the caller's `If-Match`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeConfigSetIn {
    /// The programme, resolved under the caller's tenant.
    pub id: Uuid,
    /// The replacement `{values, locked}` document (migration 0070's shape; a flat object is
    /// read as values with no locks).
    pub shared_config: Value,
}

/// The programme's shared configuration as both `programme_config.*` actions return it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeConfigOut {
    /// The programme.
    pub programme_id: String,
    /// The stored `{values, locked}` document.
    pub shared_config: Value,
    /// The programme row's version (the `ETag` a `set` must echo as `If-Match`).
    pub version: i64,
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
    /// The value stream this programme belongs to (#1595 P2).
    pub value_stream_id: String,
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

// ── programme streams and the stream × tranche matrix (#1592) ────────────────────────────

/// `programmes.stream_create`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeStreamCreateIn {
    /// The programme the stream belongs to.
    pub programme_id: Uuid,
    /// The stable code within the programme.
    pub code: String,
    /// The display title.
    pub title: String,
    /// The accountable job.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_job_id: Option<Uuid>,
}

/// `programmes.stream_list`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeStreamListIn {
    /// The programme whose streams are read.
    pub programme_id: Uuid,
    /// Include retired streams; false (the default) lists the live ones.
    #[serde(default)]
    pub include_retired: bool,
}

/// One programme stream.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeStreamOut {
    /// The row id.
    pub id: String,
    /// The programme.
    pub programme_id: String,
    /// The stable code within the programme.
    pub code: String,
    /// The display title.
    pub title: String,
    /// The accountable job.
    pub owner_job_id: Option<String>,
    /// When the stream was retired; `None` while live.
    pub retired_at: Option<DateTime<Utc>>,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the stream was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

/// `programmes.project_assign` — a project joins one stream and one tranche of its programme.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeProjectAssignIn {
    /// The project.
    pub project_id: Uuid,
    /// The stream of the same programme.
    pub stream_id: Uuid,
    /// The tranche of the same programme.
    pub tranche_id: Uuid,
    /// The first day of the membership; today when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effective_from: Option<NaiveDate>,
}

/// `programmes.project_unassign`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeProjectUnassignIn {
    /// The project whose active stream and tranche memberships are closed.
    pub project_id: Uuid,
}

/// `programmes.stream_matrix`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeStreamMatrixIn {
    /// The programme whose matrix is read.
    pub programme_id: Uuid,
}

/// One project's active stream membership.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeStreamMembershipOut {
    /// The membership row.
    pub id: String,
    /// The project.
    pub project_id: String,
    /// The stream.
    pub stream_id: String,
    /// The first day of the membership.
    pub effective_from: NaiveDate,
    /// The last day; `None` while active.
    pub effective_to: Option<NaiveDate>,
}

/// One project's active tranche membership.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeTrancheMembershipOut {
    /// The membership row.
    pub id: String,
    /// The project.
    pub project_id: String,
    /// The tranche.
    pub tranche_id: String,
    /// The first day of the membership.
    pub effective_from: NaiveDate,
    /// The last day; `None` while active.
    pub effective_to: Option<NaiveDate>,
}

/// `programmes.project_assign`'s answer: both memberships it read back.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeProjectAssignmentOut {
    /// The project.
    pub project_id: String,
    /// The active stream membership.
    pub stream: ProgrammeStreamMembershipOut,
    /// The active tranche membership.
    pub tranche: ProgrammeTrancheMembershipOut,
}

/// One tranche column of the matrix.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeMatrixTrancheOut {
    /// The tranche id.
    pub id: String,
    /// The programme-scoped tranche number.
    pub number: i32,
    /// The tranche state.
    pub state: String,
}

/// One project of a matrix cell or the unassigned list.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeMatrixProjectOut {
    /// The project id.
    pub id: String,
    /// The stable key.
    pub key: String,
    /// The display name.
    pub name: String,
}

/// One stream × tranche cell.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeMatrixCellOut {
    /// The stream.
    pub stream_id: String,
    /// The tranche.
    pub tranche_id: String,
    /// The projects whose active memberships meet here.
    pub projects: Vec<ProgrammeMatrixProjectOut>,
}

/// `programmes.stream_matrix`'s answer: the cells and the projects missing a membership.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ProgrammeStreamMatrixOut {
    /// The programme.
    pub programme_id: String,
    /// Every stream of the programme, retired rows included.
    pub streams: Vec<ProgrammeStreamOut>,
    /// Every live tranche of the programme, in number order.
    pub tranches: Vec<ProgrammeMatrixTrancheOut>,
    /// Every stream × tranche cell, empty cells included.
    pub cells: Vec<ProgrammeMatrixCellOut>,
    /// Projects missing an active stream or tranche membership.
    pub unassigned: Vec<ProgrammeMatrixProjectOut>,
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

// ── value streams (#1595 P2) ────────────────────────────────────────────────────────────

/// `value_streams.create` — the fields a new value stream may carry.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct ValueStreamCreateIn {
    /// The key, unique within the portfolio.
    pub key: String,
    /// The display name, unique within the portfolio.
    pub name: String,
    /// The portfolio it belongs to; absent means the tenant's default portfolio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portfolio_id: Option<Uuid>,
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

/// `value_streams.update` — the editable fields. `If-Match` is the precondition; `key` and
/// `portfolio_id` are identity, not editable fields.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct ValueStreamUpdateIn {
    /// The value stream to edit, resolved under the caller's tenant.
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

/// `value_streams.list` — the portfolio filter, if any.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct ValueStreamListIn {
    /// Only value streams of this portfolio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portfolio_id: Option<Uuid>,
}

/// One value stream as every `value_streams.*` action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ValueStreamOut {
    /// The value stream id.
    pub id: String,
    /// The portfolio it belongs to.
    pub portfolio_id: String,
    /// The key, unique within the portfolio.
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
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

// ── teams (#1595 P2) ────────────────────────────────────────────────────────────────────

/// `teams.create` — the fields a new team may carry.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct TeamCreateIn {
    /// The tenant-unique key.
    pub key: String,
    /// The display name, unique per tenant.
    pub name: String,
    /// `active | paused | closed`; `active` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Free metadata; `{}` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `teams.update` — the editable fields. `If-Match` is the precondition; `key` is identity.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct TeamUpdateIn {
    /// The team to edit, resolved under the caller's tenant.
    pub id: Uuid,
    /// The new display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The new status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The new metadata; absent leaves the column unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `teams.list` — the status filter, if any.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct TeamListIn {
    /// Only teams in this status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// One team as every `teams.*` action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TeamOut {
    /// The team id.
    pub id: String,
    /// The tenant-unique key.
    pub key: String,
    /// The display name.
    pub name: String,
    /// `active | paused | closed`.
    pub status: String,
    /// Free metadata.
    pub meta: Value,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

// ── the tranche ↔ team membership (#1595 P2) ────────────────────────────────────────────

/// `tranche_teams.add | remove` — one membership key.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheTeamIn {
    /// The tranche (the ART).
    pub tranche_id: Uuid,
    /// The team.
    pub team_id: Uuid,
}

/// `tranche_teams.list` — the tranche whose members are read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheTeamListIn {
    /// The tranche (the ART).
    pub tranche_id: Uuid,
}

/// One membership as `tranche_teams.add | remove` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheTeamOut {
    /// The membership row id.
    pub id: String,
    /// The tranche (the ART).
    pub tranche_id: String,
    /// The team.
    pub team_id: String,
    /// When the team joined the tranche.
    pub created_at: DateTime<Utc>,
}

/// One member team of a tranche, with the team's own identity.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TrancheTeamMemberOut {
    /// The membership row id.
    pub id: String,
    /// The tranche (the ART).
    pub tranche_id: String,
    /// The team.
    pub team_id: String,
    /// The team's key.
    pub team_key: String,
    /// The team's display name.
    pub team_name: String,
    /// When the team joined the tranche.
    pub created_at: DateTime<Utc>,
}

// ── business capabilities (#1595 P3) ────────────────────────────────────────────────────

/// `business_capabilities.create` — the fields a new capability may carry.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct BusinessCapabilityCreateIn {
    /// The key, unique within the portfolio.
    pub key: String,
    /// The display name.
    pub name: String,
    /// What the capability enables; empty when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The portfolio it belongs to; absent means the tenant's default portfolio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portfolio_id: Option<Uuid>,
    /// The parent capability, when the capability is decomposed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Uuid>,
    /// `active | retired`; `active` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Free metadata; `{}` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `business_capabilities.update` — the editable fields. `If-Match` is the precondition; `key`
/// and `portfolio_id` are identity, not editable fields.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct BusinessCapabilityUpdateIn {
    /// The capability to edit, resolved under the caller's tenant.
    pub id: Uuid,
    /// The new display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The new description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The new parent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Uuid>,
    /// The new status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The new metadata; absent leaves the column unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `business_capabilities.list` — the portfolio filter, if any.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct BusinessCapabilityListIn {
    /// Only capabilities of this portfolio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portfolio_id: Option<Uuid>,
}

/// One business capability as every `business_capabilities.*` action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BusinessCapabilityOut {
    /// The capability id.
    pub id: String,
    /// The portfolio it belongs to.
    pub portfolio_id: String,
    /// The parent capability, when decomposed.
    pub parent_id: Option<String>,
    /// The key, unique within the portfolio.
    pub key: String,
    /// The display name.
    pub name: String,
    /// What the capability enables.
    pub description: String,
    /// `active | retired`.
    pub status: String,
    /// Free metadata.
    pub meta: Value,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

// ── epics (#1595 P3) ────────────────────────────────────────────────────────────────────

/// `epics.create` — the fields a new epic may carry.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct EpicCreateIn {
    /// The key, unique within the portfolio.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The hypothesis and its outcome; empty when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The portfolio it belongs to; absent means the tenant's default portfolio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portfolio_id: Option<Uuid>,
    /// The initial portfolio-kanban state; `funnel` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// The value stream the epic is funded from, when named; it must be in the portfolio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_stream_id: Option<Uuid>,
    /// `now | next | later`; `now` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizon: Option<String>,
    /// The lean business case; empty when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_case: Option<String>,
    /// Free metadata; `{}` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `epics.update` — the editable fields. `If-Match` is the precondition; the kanban transition
/// is its own guarded action, so `state` is not edited here. A funding change
/// (`funding_state`/`funded_cents`) is checked against the value stream's guardrail.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct EpicUpdateIn {
    /// The epic to edit, resolved under the caller's tenant.
    pub id: Uuid,
    /// The new display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The new description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The new value stream; absent leaves the column unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_stream_id: Option<Uuid>,
    /// The new planning horizon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizon: Option<String>,
    /// The new lean business case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_case: Option<String>,
    /// `unfunded | funded | closed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub funding_state: Option<String>,
    /// The funded amount in whole cents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub funded_cents: Option<i64>,
    /// The new metadata; absent leaves the column unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `epics.transition` — the one guarded way to move an epic along the portfolio kanban.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct EpicTransitionIn {
    /// The epic to move, resolved under the caller's tenant.
    pub id: Uuid,
    /// The state the epic moves to; the edge from its current state must be legal.
    pub state: String,
}

/// `epics.list` — the portfolio and state filters, if any.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct EpicListIn {
    /// Only epics of this portfolio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portfolio_id: Option<Uuid>,
    /// Only epics in this portfolio-kanban state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

/// One epic as every `epics.*` action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct EpicOut {
    /// The epic id.
    pub id: String,
    /// The portfolio it belongs to.
    pub portfolio_id: String,
    /// The key, unique within the portfolio.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The hypothesis and its outcome.
    pub description: String,
    /// `funnel | reviewing | analyzing | portfolio_backlog | implementing | done`.
    pub state: String,
    /// The value stream the epic is funded from, when named.
    pub value_stream_id: Option<String>,
    /// `now | next | later`.
    pub horizon: String,
    /// The lean business case.
    pub business_case: String,
    /// `unfunded | funded | closed`.
    pub funding_state: String,
    /// The funded amount in whole cents, when funded.
    pub funded_cents: Option<i64>,
    /// Free metadata.
    pub meta: Value,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

// ── strategic themes (#1595 P5) ────────────────────────────────────────────────────────

/// `strategic_themes.create` — the fields a new theme may carry.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct StrategicThemeCreateIn {
    /// The key, unique within the portfolio.
    pub key: String,
    /// The display name.
    pub name: String,
    /// What the theme invests in; empty when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The portfolio it belongs to; absent means the tenant's default portfolio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portfolio_id: Option<Uuid>,
    /// `active | retired`; `active` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Free metadata; `{}` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `strategic_themes.update` — the editable fields. `If-Match` is the precondition; `key` and
/// `portfolio_id` are identity, not editable fields.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct StrategicThemeUpdateIn {
    /// The theme to edit, resolved under the caller's tenant.
    pub id: Uuid,
    /// The new display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The new description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The new status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The new metadata; absent leaves the column unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `strategic_themes.list` — the portfolio filter, if any.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct StrategicThemeListIn {
    /// Only themes of this portfolio.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portfolio_id: Option<Uuid>,
}

/// One strategic theme as every `strategic_themes.*` action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct StrategicThemeOut {
    /// The theme id.
    pub id: String,
    /// The portfolio it belongs to.
    pub portfolio_id: String,
    /// The key, unique within the portfolio.
    pub key: String,
    /// The display name.
    pub name: String,
    /// What the theme invests in.
    pub description: String,
    /// `active | retired`.
    pub status: String,
    /// Free metadata.
    pub meta: Value,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

// ── value-stream budgets (#1595 P5) ────────────────────────────────────────────────────

/// `value_stream_budgets.create` — the fields a new budget may carry.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct ValueStreamBudgetCreateIn {
    /// The value stream the budget guards.
    pub value_stream_id: Uuid,
    /// The budget's display label; empty when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The guardrail, in whole cents.
    pub amount_cents: i64,
    /// Free metadata; `{}` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `value_stream_budgets.update` — the editable fields. `If-Match` is the precondition;
/// `value_stream_id` is identity, not an editable field.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct ValueStreamBudgetUpdateIn {
    /// The budget to edit, resolved under the caller's tenant.
    pub id: Uuid,
    /// The new display label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The new guardrail, in whole cents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount_cents: Option<i64>,
    /// The new metadata; absent leaves the column unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `value_stream_budgets.list` — the value-stream filter, if any.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct ValueStreamBudgetListIn {
    /// Only the budget of this value stream.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_stream_id: Option<Uuid>,
}

/// One value-stream budget as every `value_stream_budgets.*` action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ValueStreamBudgetOut {
    /// The budget id.
    pub id: String,
    /// The value stream the budget guards.
    pub value_stream_id: String,
    /// The budget's display label.
    pub label: String,
    /// The guardrail, in whole cents.
    pub amount_cents: i64,
    /// Free metadata.
    pub meta: Value,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

// ── features (#1595 P3) ─────────────────────────────────────────────────────────────────

/// `features.create` — the fields a new feature may carry.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct FeatureCreateIn {
    /// The tranche (the ART) the feature is scoped to.
    pub tranche_id: Uuid,
    /// The key, unique within the tranche.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The epic the feature decomposes, when one is named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub epic_id: Option<Uuid>,
    /// The team that delivers the feature; it must be a member of the tranche.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_id: Option<Uuid>,
    /// What the feature delivers; empty when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `exploration | architecture | infrastructure | compliance`; absent is a business feature.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabler_kind: Option<String>,
    /// `active | retired`; `active` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Free metadata; `{}` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `features.update` — the editable fields. `If-Match` is the precondition; `key` and
/// `tranche_id` are identity, not editable fields.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct FeatureUpdateIn {
    /// The feature to edit, resolved under the caller's tenant.
    pub id: Uuid,
    /// The new epic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub epic_id: Option<Uuid>,
    /// The new team; it must be a member of the feature's tranche.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_id: Option<Uuid>,
    /// The new display name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The new description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The new enabler kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabler_kind: Option<String>,
    /// The new status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The new metadata; absent leaves the column unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `features.list` — the tranche, epic and team filters, if any.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct FeatureListIn {
    /// Only features of this tranche (the ART).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tranche_id: Option<Uuid>,
    /// Only features of this epic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub epic_id: Option<Uuid>,
    /// Only features delivered by this team.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_id: Option<Uuid>,
}

/// One feature as every `features.*` action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct FeatureOut {
    /// The feature id.
    pub id: String,
    /// The tranche (the ART) it is scoped to.
    pub tranche_id: String,
    /// The epic it decomposes, when one is named.
    pub epic_id: Option<String>,
    /// The team that delivers it, when one is named.
    pub team_id: Option<String>,
    /// The key, unique within the tranche.
    pub key: String,
    /// The display name.
    pub name: String,
    /// What the feature delivers.
    pub description: String,
    /// `exploration | architecture | infrastructure | compliance`; null is a business feature.
    pub enabler_kind: Option<String>,
    /// `active | retired`.
    pub status: String,
    /// Free metadata.
    pub meta: Value,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

// ── PI commitments (#1595 P4) ───────────────────────────────────────────────────────────

/// `pi_objectives.create` — one team's commitment inside a PI.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PiObjectiveCreateIn {
    /// The PI cadence.
    pub cadence_id: Uuid,
    /// The committing team; it must be a member of the PI's tranche.
    pub team_id: Uuid,
    /// The key, unique per team per PI.
    pub key: String,
    /// The objective in outcome form.
    pub name: String,
    /// Planned business value (an integer, the template's type).
    pub planned_value: i32,
    /// Actual business value, when already known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actual_value: Option<i32>,
    /// `planned | committed | stretch | done | cancelled`; `planned` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Free metadata; `{}` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `pi_objectives.update` — the editable fields; `If-Match` is the precondition.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PiObjectiveUpdateIn {
    /// The objective to edit, resolved under the caller's tenant.
    pub id: Uuid,
    /// The new objective text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The new planned value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planned_value: Option<i32>,
    /// The new actual value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actual_value: Option<i32>,
    /// The new status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The new metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `pi_objectives.list` — the PI, optionally narrowed to one team.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PiObjectiveListIn {
    /// The PI cadence.
    pub cadence_id: Uuid,
    /// Only this team's objectives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_id: Option<Uuid>,
}

/// One PI objective as every `pi_objectives.*` action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PiObjectiveOut {
    /// The objective id.
    pub id: String,
    /// The PI cadence.
    pub cadence_id: String,
    /// The committing team.
    pub team_id: String,
    /// The key, unique per team per PI.
    pub key: String,
    /// The objective in outcome form.
    pub name: String,
    /// Planned business value.
    pub planned_value: i32,
    /// Actual business value, when recorded.
    pub actual_value: Option<i32>,
    /// `planned | committed | stretch | done | cancelled`.
    pub status: String,
    /// Free metadata.
    pub meta: Value,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

/// `pi_risks.create` — one ROAM risk inside a PI.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PiRiskCreateIn {
    /// The PI cadence.
    pub cadence_id: Uuid,
    /// The owning team, when one is named; it must be a member of the PI's tranche.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_id: Option<Uuid>,
    /// The key, unique per PI.
    pub key: String,
    /// What could go wrong.
    pub description: String,
    /// `resolved | owned | accepted | mitigated`.
    pub roam: String,
    /// The person who owns it, when one is named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_user_id: Option<Uuid>,
    /// The mitigation; empty when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mitigation: Option<String>,
    /// Free metadata; `{}` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `pi_risks.update` — the editable fields; `If-Match` is the precondition.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PiRiskUpdateIn {
    /// The risk to edit, resolved under the caller's tenant.
    pub id: Uuid,
    /// The new owning team; it must be a member of the PI's tranche.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_id: Option<Uuid>,
    /// The new description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The new ROAM disposition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roam: Option<String>,
    /// The new owner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_user_id: Option<Uuid>,
    /// The new mitigation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mitigation: Option<String>,
    /// The new metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `pi_risks.list` — the PI, optionally narrowed to one team.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PiRiskListIn {
    /// The PI cadence.
    pub cadence_id: Uuid,
    /// Only this team's risks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_id: Option<Uuid>,
}

/// One PI risk as every `pi_risks.*` action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PiRiskOut {
    /// The risk id.
    pub id: String,
    /// The PI cadence.
    pub cadence_id: String,
    /// The owning team, when one is named.
    pub team_id: Option<String>,
    /// The key, unique per PI.
    pub key: String,
    /// What could go wrong.
    pub description: String,
    /// `resolved | owned | accepted | mitigated`.
    pub roam: String,
    /// The person who owns it, when one is named.
    pub owner_user_id: Option<String>,
    /// The mitigation.
    pub mitigation: String,
    /// Free metadata.
    pub meta: Value,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}

/// `pi_confidence_votes.cast` — one team's vote for one PI (a re-vote updates it).
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PiConfidenceVoteCastIn {
    /// The PI cadence.
    pub cadence_id: Uuid,
    /// The voting team; it must be a member of the PI's tranche.
    pub team_id: Uuid,
    /// 1–5.
    pub vote: i16,
    /// Free metadata; `{}` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta: Option<Value>,
}

/// `pi_confidence_votes.list` — the PI, optionally narrowed to one team.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct PiConfidenceVoteListIn {
    /// The PI cadence.
    pub cadence_id: Uuid,
    /// Only this team's vote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team_id: Option<Uuid>,
}

/// One confidence vote as every `pi_confidence_votes.*` action returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PiConfidenceVoteOut {
    /// The vote id.
    pub id: String,
    /// The PI cadence.
    pub cadence_id: String,
    /// The voting team.
    pub team_id: String,
    /// 1–5.
    pub vote: i16,
    /// Free metadata.
    pub meta: Value,
    /// The row version (`ETag`).
    pub version: i64,
    /// When the row was created.
    pub created_at: DateTime<Utc>,
    /// When it last changed.
    pub updated_at: DateTime<Utc>,
}
