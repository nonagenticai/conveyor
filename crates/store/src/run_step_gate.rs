#![forbid(unsafe_code)]
//! `run_step_gate` — the per-step fail-closed gate's verdict evidence (conveyor#2359 P4).
//!
//! One row per ask: the gate the agent loop consulted before a step, the verdict it returned and
//! how long it took. The table is evidence, not authorisation: nothing here decides an approval.
//! The one approval read ([`pending_approvals_tx`]) is the read-only context the gate receives;
//! destructive authorisation stays `require_approval_tx` in the action layer.
//!
//! Every function takes the caller's already-scoped connection and binds the tenant it scopes to,
//! so a single-column FK can never cross tenants (CONTRACT §2).

use conveyor_domain::TenantId;
use sqlx::PgConnection;
use uuid::Uuid;

/// One verdict to record.
#[derive(Clone, Debug)]
pub struct NewStepGate<'a> {
    /// The run the step belongs to.
    pub run_id: Uuid,
    /// The `run_step` the executor was driving, when it had one.
    pub run_step_id: Option<Uuid>,
    /// The 1-based step/turn ordinal the loop was about to take.
    pub position: i32,
    /// `allow | pending | deny`.
    pub verdict: &'a str,
    /// The gate's own reason, when it gave one.
    pub reason: Option<&'a str>,
    /// The destination that answered.
    pub gate_ref: Option<&'a str>,
    /// The measured round trip.
    pub latency_ms: Option<i32>,
}

/// A pending approval named to the gate as read-only context.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct PendingApproval {
    /// The approval's id.
    pub id: Uuid,
    /// The gate it answers.
    pub gate: String,
}

/// Record one verdict.
pub async fn insert_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewStepGate<'_>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO run_step_gate
             (tenant_id, run_id, run_step_id, position, verdict, reason, gate_ref, latency_ms)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(new.run_id)
    .bind(new.run_step_id)
    .bind(new.position)
    .bind(new.verdict)
    .bind(new.reason)
    .bind(new.gate_ref)
    .bind(new.latency_ms)
    .fetch_one(conn)
    .await
}

/// The pending approvals on a run — read, never decided. The gate receives these as context so it
/// can answer `pending` for work that is already waiting on a person.
pub async fn pending_approvals_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Vec<PendingApproval>, sqlx::Error> {
    sqlx::query_as::<_, PendingApproval>(
        "SELECT id, gate
           FROM approval
          WHERE tenant_id = $1 AND run_id = $2 AND status = 'pending'
          ORDER BY created_at, id",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_all(conn)
    .await
}
