#![forbid(unsafe_code)]
//! Sales lead-to-order transitions (AS-33, conveyor#2719).
//!
//! A sales advance is one recorded transition of a lead card along a published sales procedure.
//! The row keeps the procedure version, step, the lane the card moved between, the state labels
//! and the evidence supplied with the advance, so the card's move is traceable to the step that
//! authorised it.

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::Value;
use sqlx::{AssertSqlSafe, PgConnection};
use uuid::Uuid;

/// One sales transition to write.
#[derive(Clone, Debug)]
pub struct NewSalesTransition {
    /// The lead card that moved.
    pub card_id: Uuid,
    /// The published process version that drove the move.
    pub process_id: Uuid,
    /// The process key the caller resolved.
    pub process_key: String,
    /// The procedure step row.
    pub process_step_id: Uuid,
    /// The 1-based step position.
    pub step_position: i32,
    /// The step's action, when it has one.
    pub step_action: Option<String>,
    /// The step's gate kind, when it parks on a gate.
    pub step_gate: Option<String>,
    /// The lane the card moved from.
    pub from_list_id: Uuid,
    /// The lane the card moved to.
    pub to_list_id: Uuid,
    /// The state label before the advance.
    pub from_state: String,
    /// The state label of the step.
    pub to_state: String,
    /// The evidence recorded with the advance.
    pub evidence: Value,
    /// The accountable seat of the lead.
    pub accountable_seat: Uuid,
    /// The actor that requested the advance.
    pub actor_id: Uuid,
}

/// One recorded transition row.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct SalesTransitionRecord {
    /// Row id.
    pub id: Uuid,
    /// The lead card.
    pub card_id: Uuid,
    /// The published process version.
    pub process_id: Uuid,
    /// The process key.
    pub process_key: String,
    /// The procedure step row.
    pub process_step_id: Option<Uuid>,
    /// The 1-based step position.
    pub step_position: i32,
    /// The step action, when it has one.
    pub step_action: Option<String>,
    /// The step gate, when it parks on one.
    pub step_gate: Option<String>,
    /// The lane moved from.
    pub from_list_id: Uuid,
    /// The lane moved to.
    pub to_list_id: Uuid,
    /// The state before the advance.
    pub from_state: String,
    /// The state of the step.
    pub to_state: String,
    /// The evidence recorded with the advance.
    pub evidence: Value,
    /// The lead's accountable seat.
    pub accountable_seat: Uuid,
    /// The requesting actor.
    pub actor_id: Uuid,
    /// When the transition was written.
    pub created_at: DateTime<Utc>,
}

const COLUMNS: &str = "id, card_id, process_id, process_key, process_step_id, step_position, \
                       step_action, step_gate, from_list_id, to_list_id, from_state, to_state, \
                       evidence, accountable_seat, actor_id, created_at";

/// The last step position this card reached under this process version.
pub async fn last_step_position_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    process_id: Uuid,
) -> Result<Option<i32>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT max(step_position) FROM sales_transition
          WHERE tenant_id = $1 AND card_id = $2 AND process_id = $3",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(process_id)
    .fetch_one(&mut *conn)
    .await
}

/// Insert one recorded sales transition.
pub async fn insert_transition_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewSalesTransition,
) -> Result<SalesTransitionRecord, sqlx::Error> {
    let sql = format!(
        "INSERT INTO sales_transition
             (tenant_id, card_id, process_id, process_key, process_step_id, step_position,
              step_action, step_gate, from_list_id, to_list_id, from_state, to_state, evidence,
              accountable_seat, actor_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
         RETURNING {COLUMNS}"
    );
    sqlx::query_as(AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(new.card_id)
        .bind(new.process_id)
        .bind(&new.process_key)
        .bind(new.process_step_id)
        .bind(new.step_position)
        .bind(new.step_action.as_deref())
        .bind(new.step_gate.as_deref())
        .bind(new.from_list_id)
        .bind(new.to_list_id)
        .bind(&new.from_state)
        .bind(&new.to_state)
        .bind(&new.evidence)
        .bind(new.accountable_seat)
        .bind(new.actor_id)
        .fetch_one(&mut *conn)
        .await
}
