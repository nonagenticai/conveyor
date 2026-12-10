#![forbid(unsafe_code)]
//! The portfolio action surface that survives the S00 verdicts: programmes and stakeholders
//! (S08 Part A §5.2).
//!
//! ⚠️ 2026-11-08: `project_capabilities.*`, `deliverables.*` and `registers.*` (14 actions) were deleted with
//! migration 0011; the usage inventory measured `pm_project_capabilities`, `project_deliverables`/
//! `project_milestones` and `pm_resources`/`pm_risks`/`pm_benefits` at zero rows and no consumer in the 348
//! flows. `project_stakeholder` survives on 21 live rows.
//!
//! Every action is one `#[action]` declaration in a family module under this one; the
//! registry, the OpenAPI operation, the MCP tool and the invocation route are projections of
//! it (S04 §5.1). Nothing here speaks SQL directly — the queries live
//! [`conveyor_store::portfolio`] (CONTRACT §1) — and every `project_id` is resolved in the
//! caller's tenant before a write, because a single-column FK does not enforce tenancy
//! (CONTRACT §2).
//!
//! **One event pattern: the action layer emits.** Every create, update and delete here
//! appends exactly one `portfolio.changed` row through [`emit_portfolio_event`], in the
//! mutation's transaction (CONTRACT §7). The store writes no event, so the row and its
//! doorbell still cannot be separated — a caller cannot commit the mutation without the
//! announcement — and the workspace keeps one pattern: actions emit, the store never does.
//! The payload is `{entity, id, op}` where `entity` is the family (`programme`, `stakeholder`)
//! and `op` is `created`, `updated` or `deleted`; the topic is `<aggregate>:<id>`, so a
//! subscriber can watch one row or every row of a table.
//!
//! **Preconditions.** Every `update` and every `delete` is `If-Match`-guarded (CONTRACT §3):
//! the record is read first so the `412` carries the current representation, and a missing,
//! zero, negative or malformed version is the same refusal as a stale one. Reads emit nothing.
//!
//! `programmes.*` is declared here but writes S03's `programme`; it needs no table of its own.
//! **All nine surviving actions — programmes included — are scoped `portfolio:read` /
//! `portfolio:write`**, and `portfolio:write` is granted to `member`/`admin`/`owner`. They are
//! *not* `projects:read`/`projects:write`: `projects:write` is admin-only, which would make
//! `stakeholders.create` admin work — a member owns those.

use conveyor_domain::Version;
use conveyor_store as store;
use conveyor_store::portfolio::PortfolioStoreError;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};

// 2026-11-08: `capabilities`, `deliverables` and `registers` were deleted with migration 0011 — the S00 usage
// inventory measured their tables at zero, so their 14 actions went too. Programmes and stakeholders stay.
pub mod business_capabilities;
pub mod epics;
pub mod features;
pub mod pi_commitments;
pub mod portfolios;
pub mod programmes;
pub mod stakeholders;
pub mod strategic_themes;
pub mod teams;
pub mod tranche_teams;
pub mod value_stream_budgets;
pub mod value_streams;
pub mod views;

pub use views::*;

/// The problem mappers live in `control` and are re-exported rather than copied: one place
/// decides how a store failure, a parent miss or a refused precondition renders, so the
/// portfolio surface refuses exactly like the control plane (CONTRACT §14 — one rule, not two).
pub use crate::control::{etag_of, invalid, parent_error, require_precondition_with, store_error};

/// The one event type every portfolio mutation emits (S08 §5.11).
///
/// Defined in [`conveyor_store::portfolio`] and re-exported here: one spelling, so no action
/// can invent a second one.
pub const PORTFOLIO_CHANGED: &str = store::portfolio::PORTFOLIO_CHANGED;

/// Append one `portfolio.changed` row in the caller's transaction.
///
/// **The action layer is the one emitter.** The store writes no event (S08 Part A §5.11): a
/// mutation's announcement is appended here, in the same transaction as the row it describes,
/// so the row and its `pg_notify` doorbell still commit or roll back together and a caller
/// cannot separate a mutation from its announcement. `entity` is the family the payload names
/// and `aggregate_type` is the table that owns the emitter; the topic is `<aggregate>:<id>`.
///
/// This calls `store::outbox::append` directly and deliberately does **not** go through
/// [`crate::board::events::append_raw_event`], which also fans out webhook deliveries — a
/// portfolio event has never created a delivery and must not start.
pub async fn emit_portfolio_event(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    entity: &'static str,
    aggregate_type: &'static str,
    id: Uuid,
    op: &'static str,
) -> Result<(), ActionError> {
    let row = store::NewEvent {
        topic: format!("{aggregate_type}:{id}"),
        event_type: PORTFOLIO_CHANGED.to_owned(),
        aggregate_type: aggregate_type.to_owned(),
        aggregate_id: id,
        payload: serde_json::json!({ "entity": entity, "id": id, "op": op }),
        correlation_id: None,
        causation_id: None,
    };
    store::outbox::append(&mut *conn, ctx.tenant, &row)
        .await
        .map_err(|error| {
            // The outbox insert is part of the mutation's transaction, so this refusal rolls
            // the row back with it: a portfolio row is never written unannounced.
            tracing::error!(
                %error,
                entity,
                op,
                action = ctx.action,
                "append the portfolio.changed event"
            );
            ActionError::internal()
        })?;
    Ok(())
}

/// The row's `version` as the `i64` an output document carries.
pub fn version_i64(version: Version) -> i64 {
    i64::try_from(version.get()).unwrap_or(i64::MAX)
}

/// A trimmed optional string; absent and whitespace-only are the same "not supplied".
///
/// A blank `phase_code` or `severity` is not a value the table should hold — it is a caller
/// who meant to omit the field.
pub fn trimmed(value: Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

/// A portfolio store failure as the status the caller can act on.
///
/// A malformed cursor is a `422`; a stale version is a `412`, which `update`/`delete` normally
/// build themselves so the problem body carries the row; a missing parent is the `404`/`422`
/// [`parent_error`] decides.
pub fn portfolio_error(error: PortfolioStoreError, action: &str) -> ActionError {
    match error {
        PortfolioStoreError::NotFound => ActionError::resource_not_found("such portfolio row"),
        PortfolioStoreError::VersionMismatch { current } => ActionError::precondition(format!(
            "{action}: the row is at version {}, not the version the caller supplied",
            current.get()
        )),
        PortfolioStoreError::BadCursor => invalid(
            "cursor",
            "invalid_value",
            "not a cursor this service issued",
        ),
        PortfolioStoreError::UnknownBaselineKind => invalid(
            "kind",
            "unknown_kind",
            "kind must be management, governance or boundary",
        ),
        PortfolioStoreError::AlreadyApproved => ActionError::new(
            409,
            "already_approved",
            "the baseline already carries an approver",
        ),
        PortfolioStoreError::StreamNotFound => {
            ActionError::resource_not_found("such programme stream")
        }
        PortfolioStoreError::StreamProgrammeMismatch => invalid(
            "programme_id",
            "stream_programme_mismatch",
            "the stream belongs to a different programme than the project",
        ),
        PortfolioStoreError::TrancheProgrammeMismatch => invalid(
            "programme_id",
            "tranche_programme_mismatch",
            "the tranche belongs to a different programme than the project",
        ),
        PortfolioStoreError::StreamRetired => ActionError::new(
            409,
            "stream_retired",
            "the stream is retired and cannot take new work",
        ),
        PortfolioStoreError::NoActiveMembership { what } => ActionError::new(
            404,
            "not_found",
            format!("the project has no active {what} membership"),
        ),
        PortfolioStoreError::TrancheNotFound => {
            ActionError::resource_not_found("such programme tranche")
        }
        PortfolioStoreError::StreamOwnerNotFound => ActionError::resource_not_found("such job"),
        PortfolioStoreError::Parent(error) => parent_error(error, action),
        PortfolioStoreError::Closure(error) => crate::spine::spine_error(error, action),
        PortfolioStoreError::SafeLevels(error) => safe_level_error(error, action),
        PortfolioStoreError::Database(error) => store_error(error, action),
    }
}

/// A safe-levels store failure as the status the caller can act on.
///
/// The value-stream/team/membership families share this mapper so a miss and a stale version
/// refuse exactly like every other portfolio row.
pub fn safe_level_error(
    error: conveyor_store::safe_levels::SafeLevelStoreError,
    action: &str,
) -> ActionError {
    use conveyor_store::safe_levels::SafeLevelStoreError;
    match error {
        SafeLevelStoreError::NotFound(what) => ActionError::resource_not_found(what),
        SafeLevelStoreError::VersionMismatch { current } => ActionError::precondition(format!(
            "{action}: the row is at version {}, not the version the caller supplied",
            current.get()
        )),
        SafeLevelStoreError::ValueStreamOutsidePortfolio { .. } => invalid(
            "value_stream_id",
            "invalid_value",
            "the value stream is not in the programme's portfolio",
        ),
        SafeLevelStoreError::TeamInUseByFeature { .. } => ActionError::new(
            409,
            "team_in_use_by_feature",
            "a feature in the tranche names this team; reassign the feature before removing the \
             membership",
        ),
        SafeLevelStoreError::Parent(error) => parent_error(error, action),
        SafeLevelStoreError::Database(error) => store_error(error, action),
    }
}

/// The status vocabulary of the P3 rows (`active | retired`).
pub fn validate_active_retired(status: &str) -> Result<(), ActionError> {
    if matches!(status, "active" | "retired") {
        Ok(())
    } else {
        Err(invalid(
            "status",
            "unknown_value",
            "status must be active or retired",
        ))
    }
}

/// A safe-work-items store failure as the status the caller can act on.
///
/// A miss is `404`; a stale version is `412` (the update families normally build their own so
/// the body carries the row); an epic/team/parent that disagrees with the row's portfolio or
/// tranche is a `422` naming the field the caller can fix.
pub fn safe_work_item_error(
    error: conveyor_store::safe_work_items::SafeWorkItemStoreError,
    action: &str,
) -> ActionError {
    use conveyor_store::safe_work_items::SafeWorkItemStoreError;
    match error {
        SafeWorkItemStoreError::NotFound(what) => ActionError::resource_not_found(what),
        SafeWorkItemStoreError::VersionMismatch { current } => ActionError::precondition(format!(
            "{action}: the row is at version {}, not the version the caller supplied",
            current.get()
        )),
        SafeWorkItemStoreError::EpicOutsidePortfolio { .. } => invalid(
            "epic_id",
            "invalid_value",
            "the epic is not in the feature's portfolio (through its tranche's programme)",
        ),
        SafeWorkItemStoreError::CapabilityOutsidePortfolio { .. } => invalid(
            "parent_id",
            "invalid_value",
            "the parent is not in the business capability's portfolio",
        ),
        SafeWorkItemStoreError::CapabilityCycle { .. } => invalid(
            "parent_id",
            "invalid_value",
            "the parent is a descendant of this business capability",
        ),
        SafeWorkItemStoreError::FeatureTeamNotInTranche { .. } => invalid(
            "team_id",
            "invalid_value",
            "the team is not a member of the feature's tranche",
        ),
        SafeWorkItemStoreError::ValueStreamOutsidePortfolio { .. } => invalid(
            "value_stream_id",
            "invalid_value",
            "the value stream is not in the epic's portfolio",
        ),
        SafeWorkItemStoreError::FundingMissingValueStream => invalid(
            "value_stream_id",
            "required",
            "funding an epic requires its value stream",
        ),
        SafeWorkItemStoreError::FundingMissingAmount => invalid(
            "funded_cents",
            "required",
            "funding an epic requires the funded amount",
        ),
        SafeWorkItemStoreError::FundingRequiresState => invalid(
            "funding_state",
            "required",
            "funded_cents is accepted only when the epic is funded",
        ),
        SafeWorkItemStoreError::BudgetMissing { .. } => invalid(
            "value_stream_id",
            "invalid_value",
            "the value stream has no budget; create one before funding",
        ),
        SafeWorkItemStoreError::FundingExceedsGuardrail {
            guardrail_cents,
            funded_cents,
            requested_cents,
        } => invalid(
            "guardrail",
            "invalid_value",
            format!(
                "the funding would exceed the value stream's guardrail: guardrail \
                 {guardrail_cents} cents, already funded {funded_cents}, requested \
                 {requested_cents}"
            ),
        ),
        SafeWorkItemStoreError::Database(error) => store_error(error, action),
    }
}

/// A strategic-theme or value-stream-budget store failure as the status the caller can act on.
///
/// A miss is `404`, a stale `If-Match` is `412`; nothing here is a caller-fixable refusal.
pub fn portfolio_governance_error(
    error: conveyor_store::portfolio_governance::PortfolioGovernanceStoreError,
    action: &str,
) -> ActionError {
    use conveyor_store::portfolio_governance::PortfolioGovernanceStoreError;
    match error {
        PortfolioGovernanceStoreError::NotFound(what) => ActionError::resource_not_found(what),
        PortfolioGovernanceStoreError::VersionMismatch { current } => {
            ActionError::precondition(format!(
                "{action}: the row is at version {}, not the version the caller supplied",
                current.get()
            ))
        }
        PortfolioGovernanceStoreError::Database(error) => store_error(error, action),
    }
}

/// A PI-commitment store failure as the status the caller can act on.
///
/// A cadence that is not a PI, has no ART, or names a tranche/team outside it is a `422`
/// naming the field the caller can fix; a miss is `404` and a stale version `412`.
pub fn safe_cadence_error(
    error: conveyor_store::safe_cadence::SafeCadenceStoreError,
    action: &str,
) -> ActionError {
    use conveyor_store::safe_cadence::SafeCadenceStoreError;
    match error {
        SafeCadenceStoreError::NotFound(what) => ActionError::resource_not_found(what),
        SafeCadenceStoreError::VersionMismatch { current } => ActionError::precondition(format!(
            "{action}: the row is at version {}, not the version the caller supplied",
            current.get()
        )),
        SafeCadenceStoreError::CadenceNotPi { kind, .. } => invalid(
            "cadence_id",
            "invalid_value",
            format!("the cadence is {kind}, not a PI"),
        ),
        SafeCadenceStoreError::CadenceHasNoTranche { .. } => invalid(
            "cadence_id",
            "invalid_value",
            "the PI has no tranche (the ART); set one on the cadence first",
        ),
        SafeCadenceStoreError::TrancheOutsideProgramme { .. } => invalid(
            "tranche_id",
            "invalid_value",
            "the tranche is not one of the programme's tranches",
        ),
        SafeCadenceStoreError::TeamNotInTranche { .. } => invalid(
            "team_id",
            "invalid_value",
            "the team is not a member of the PI's tranche",
        ),
        SafeCadenceStoreError::Database(error) => store_error(error, action),
    }
}
