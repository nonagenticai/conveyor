//! T20 U3: the RACI actions (SPEC_V2 §4.7 D72;
//! `docs/plans/T20-org-charts-and-chain-of-command.md` §6, §8 U3; issue #1141).
//!
//! Four actions — `raci.assign|revoke|list|matrix`. The grid rules (exactly one accountable, a
//! responsible seat needs an accountable, no holder as both) live in `conveyor_store::raci`; this
//! module trims the wire input and maps every refusal to its code. The matrix is a projection of
//! the assignment rows and the position seats — never a second store.

use chrono::{DateTime, Utc};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::{invalid, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, HandlerOutput};
use store::raci::RaciStoreError;

// ── views ────────────────────────────────────────────────────────────────────────────────

/// One RACI assignment.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RaciOut {
    /// Row id.
    pub id: Uuid,
    /// `capability | department | programme | project | work_package`.
    pub subject_kind: String,
    /// The subject row.
    pub subject_id: Uuid,
    /// `R | A | C | I`.
    pub letter: String,
    /// The seat that carries the letter.
    pub position_id: Uuid,
    /// Free metadata.
    pub meta: Value,
    /// Optimistic-concurrency version.
    pub version: i64,
    /// Creation instant.
    pub created_at: DateTime<Utc>,
    /// Last change.
    pub updated_at: DateTime<Utc>,
}

/// One position column of the matrix.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MatrixPositionOut {
    /// The seat.
    pub position_id: Uuid,
    /// The seat's title.
    pub title: String,
    /// The holder; absent = vacant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holder_user_id: Option<Uuid>,
}

/// One letter one seat carries on one subject.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MatrixCellOut {
    /// The seat.
    pub position_id: Uuid,
    /// The letter it carries.
    pub letter: String,
}

/// One matrix row: a subject and its letters.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MatrixRowOut {
    /// The subject kind.
    pub subject_kind: String,
    /// The subject row.
    pub subject_id: Uuid,
    /// The letters on the subject.
    pub cells: Vec<MatrixCellOut>,
    /// Exactly one `A`, at least one `R`, and no holder carrying both.
    pub complete: bool,
}

/// The matrix read.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RaciMatrixOut {
    /// True when the tenant has exactly one active human member: the sole-holder mode, in which
    /// two different seats may share a holder as a subject's `A` and `R` (T20 U7, #1194).
    pub sole_holder: bool,
    /// The position columns.
    pub positions: Vec<MatrixPositionOut>,
    /// The subject rows.
    pub rows: Vec<MatrixRowOut>,
}

// ── inputs ───────────────────────────────────────────────────────────────────────────────

/// Assign one letter to one seat on one subject.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RaciAssignIn {
    /// `capability | department | programme | project | work_package`.
    pub subject_kind: String,
    /// The subject row.
    pub subject_id: Uuid,
    /// `R | A | C | I`.
    pub letter: String,
    /// The seat that carries the letter.
    pub position_id: Uuid,
    /// Free metadata.
    #[serde(default)]
    pub meta: Option<Value>,
}

/// Remove one assignment.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RaciRevokeIn {
    /// The assignment row.
    pub id: Uuid,
    /// The row's version; a stale value is `412`.
    pub version: i64,
}

/// Every assignment of the tenant, filtered.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct RaciListIn {
    /// Restrict to one subject kind.
    #[serde(default)]
    pub subject_kind: Option<String>,
    /// Restrict to one subject (requires `subject_kind`).
    #[serde(default)]
    pub subject_id: Option<Uuid>,
    /// Restrict to one seat.
    #[serde(default)]
    pub position_id: Option<Uuid>,
}

/// The matrix for one subject, or every assigned subject of the tenant.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
pub struct RaciMatrixIn {
    /// The subject kind (required with `subject_id`).
    #[serde(default)]
    pub subject_kind: Option<String>,
    /// The subject row.
    #[serde(default)]
    pub subject_id: Option<Uuid>,
}

// ── mapping ──────────────────────────────────────────────────────────────────────────────

fn raci_view(row: &store::raci::RaciRow) -> RaciOut {
    RaciOut {
        id: row.id,
        subject_kind: row.subject_kind.clone(),
        subject_id: row.subject_id,
        letter: row.letter.clone(),
        position_id: row.position_id,
        meta: row.meta.clone(),
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

/// Map every store refusal to its code.
///
/// Shared with `collaboration.request`, whose consultation writes the addressee's `C` letter
/// through the same store and must report the same refusals.
pub(crate) fn raci_error(error: RaciStoreError, action: &str) -> ActionError {
    match error {
        RaciStoreError::Database(error) => store_error(error, action),
        RaciStoreError::NotFound(what) => ActionError::resource_not_found(&format!("such {what}")),
        RaciStoreError::Invalid(detail) => invalid("subject_kind", "invalid_value", detail),
        RaciStoreError::AccountableExists => ActionError::new(
            409,
            "accountable_exists",
            "the subject already has an accountable",
        )
        .with_errors(vec![FieldError {
            field: "letter".to_owned(),
            code: "accountable_exists".to_owned(),
            detail: "a subject has exactly one A; revoke the current one first".to_owned(),
        }]),
        RaciStoreError::ResponsibleRequired => ActionError::new(
            422,
            "responsible_required",
            "a responsible seat needs an accountable on its subject",
        )
        .with_errors(vec![FieldError {
            field: "letter".to_owned(),
            code: "responsible_required".to_owned(),
            detail: "assign the subject's A before its R".to_owned(),
        }]),
        RaciStoreError::DualControl => ActionError::new(
            422,
            "dual_control_same_holder",
            "one holder cannot be both accountable and responsible",
        )
        .with_errors(vec![FieldError {
            field: "position_id".to_owned(),
            code: "dual_control_same_holder".to_owned(),
            detail: "the seat's holder already carries the other letter on this subject".to_owned(),
        }]),
        RaciStoreError::VersionMismatch => {
            ActionError::precondition("the assignment moved; re-read it and retry")
        }
    }
}

// ── actions ──────────────────────────────────────────────────────────────────────────────

/// Record one RACI letter.
#[crate::action(
    name = "raci.assign",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn raci_assign(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RaciAssignIn,
) -> Result<RaciOut, ActionError> {
    let row = store::raci::raci_assign_tx(
        &mut *tx,
        ctx.tenant,
        &store::raci::NewRaci {
            subject_kind: input.subject_kind.trim().to_owned(),
            subject_id: input.subject_id,
            letter: input.letter.trim().to_owned(),
            position_id: input.position_id,
            meta: input.meta.unwrap_or_else(|| serde_json::json!({})),
        },
    )
    .await
    .map_err(|error| raci_error(error, "raci.assign"))?;
    Ok(raci_view(&row))
}

/// Remove one RACI assignment.
#[crate::action(
    name = "raci.revoke",
    version = 1,
    kind = "internal",
    scopes = ["organisation:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn raci_revoke(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RaciRevokeIn,
) -> Result<HandlerOutput<()>, ActionError> {
    store::raci::raci_revoke_tx(&mut *tx, ctx.tenant, input.id, input.version)
        .await
        .map_err(|error| raci_error(error, "raci.revoke"))?;
    Ok(HandlerOutput::no_content(()))
}

/// Every assignment of the tenant, filtered.
#[crate::action(
    name = "raci.list",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn raci_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RaciListIn,
) -> Result<Vec<RaciOut>, ActionError> {
    let rows = store::raci::raci_list_tx(
        &mut *tx,
        ctx.tenant,
        input.subject_kind.as_deref(),
        input.subject_id,
        input.position_id,
    )
    .await
    .map_err(|error| raci_error(error, "raci.list"))?;
    Ok(rows.iter().map(raci_view).collect())
}

/// The matrix for one subject, or every assigned subject of the tenant.
#[crate::action(
    name = "raci.matrix",
    version = 1,
    kind = "internal",
    scopes = ["organisation:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn raci_matrix(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RaciMatrixIn,
) -> Result<RaciMatrixOut, ActionError> {
    let matrix = store::raci::raci_matrix_tx(
        &mut *tx,
        ctx.tenant,
        input.subject_kind.as_deref(),
        input.subject_id,
    )
    .await
    .map_err(|error| raci_error(error, "raci.matrix"))?;
    Ok(RaciMatrixOut {
        sole_holder: matrix.sole_holder,
        positions: matrix
            .positions
            .iter()
            .map(|position| MatrixPositionOut {
                position_id: position.position_id,
                title: position.title.clone(),
                holder_user_id: position.holder_user_id,
            })
            .collect(),
        rows: matrix
            .rows
            .iter()
            .map(|row| MatrixRowOut {
                subject_kind: row.subject_kind.clone(),
                subject_id: row.subject_id,
                cells: row
                    .cells
                    .iter()
                    .map(|cell| MatrixCellOut {
                        position_id: cell.position_id,
                        letter: cell.letter.clone(),
                    })
                    .collect(),
                complete: row.complete,
            })
            .collect(),
    })
}
