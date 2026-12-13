//! The usage ledger: one row per metered unit, written in the caller's transaction.
//!
//! A metered unit is a **tool call** or a **turn** — never a model call (those stay in
//! `inference_call`, where they are priced, so writing one here would double-count). The row is
//! inserted on the caller's own connection, so a rolled-back unit leaves no usage event.
//!
//! Idempotency: the `usage_event_unit_key (tenant_id, kind, subject)` constraint makes
//! [`record_usage_tx`] a no-op on replay (`ON CONFLICT DO NOTHING`). `subject` is the unit's own
//! stable id — `tool_call.id` or `conversation_turn.id` — so the existing unit row is the guard.

use conveyor_domain::TenantId;
use sqlx::PgConnection;
use uuid::Uuid;

/// A tool call metered against the tenant.
pub const TOOL_CALL: &str = "tool_call";
/// A conversation turn metered against the tenant.
pub const TURN: &str = "turn";

/// Record one metered unit inside the caller's transaction.
///
/// Returns `false` when the unit was already recorded (the replay is a no-op). A `true` means this
/// transaction is the one that writes the row.
pub async fn record_usage_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
    subject: &str,
    quantity: i32,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "INSERT INTO usage_event (tenant_id, kind, subject, quantity)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (tenant_id, kind, subject) DO NOTHING",
    )
    .bind(tenant.as_uuid())
    .bind(kind)
    .bind(subject)
    .bind(quantity)
    .execute(conn)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// One un-drained row as the drain sees it.
#[derive(Debug, sqlx::FromRow)]
pub struct UndrainedEvent {
    /// The row id.
    pub id: Uuid,
    /// `tool_call` or `turn`.
    pub kind: String,
    /// The metered unit's id.
    pub subject: String,
    /// Metered quantity.
    pub quantity: i32,
}

/// Claim the tenant's un-drained rows for the rest of the caller's transaction.
///
/// `FOR UPDATE SKIP LOCKED` lets a concurrent drain take a disjoint set instead of blocking. Only
/// `usage_event` is read; a model unit in `inference_call` is never selected.
pub async fn undrained_for_update_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<UndrainedEvent>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, kind, subject, quantity FROM usage_event
          WHERE tenant_id = $1 AND drained_at IS NULL
          ORDER BY at, id
          FOR UPDATE SKIP LOCKED",
    )
    .bind(tenant.as_uuid())
    .fetch_all(conn)
    .await
}

/// Mark one event drained in the caller's transaction, after the shim accepted it.
pub async fn mark_drained_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE usage_event SET drained_at = now()
          WHERE tenant_id = $1 AND id = $2 AND drained_at IS NULL",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .execute(conn)
    .await?;
    Ok(())
}

/// Count the tenant's `usage_event` rows of `kind` in the current calendar month (UTC).
///
/// The period boundary is computed in SQL with an explicit UTC conversion, so the count cannot
/// depend on the session's time zone. Only the ledger is read: model units live in
/// `inference_call` and are never counted here (conveyor#2443 P2).
pub async fn count_period_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    kind: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*)::bigint FROM usage_event
          WHERE tenant_id = $1 AND kind = $2
            AND at >= date_trunc('month', now() AT TIME ZONE 'UTC') AT TIME ZONE 'UTC'",
    )
    .bind(tenant.as_uuid())
    .bind(kind)
    .fetch_one(conn)
    .await
}
