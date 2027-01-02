#![forbid(unsafe_code)]
//! The provider-slot sync drainer: the `slot_sync_outbox` rows every endpoint save/delete enqueues
//! (migration 0235) reach `strata_rag` / `strata_ingest` here.
//!
//! The trigger runs inside the endpoint action's transaction, so the outbox row is visible only
//! after that transaction commits. This task polls the active tenants on a short cadence and calls
//! [`slot_sync::drain_pending`] for each: the store claims one pending row at a time with
//! `FOR UPDATE SKIP LOCKED` and the push takes a per-tenant owner advisory lock, so a second server
//! replica running the same task cannot duplicate a push or lose a concurrent provider slot.
//!
//! A missing strata destination or credential fails that row with the typed error text and the
//! loop continues; it is never a reason to stop draining other tenants or rows.
//!
//! Registrations skipped while the estate gateway was still refused are re-enqueued at start and
//! then every [`REQUEUE_POLL`]. It repeats because a replica of the previous release that still
//! drains during a rollout skips them again with the old reason.

use std::time::{Duration, Instant};

use conveyor_actions::integrations::slot_sync;
use conveyor_store as store;
use sqlx::PgPool;

use crate::shutdown;

/// How often the drainer sweeps the active tenants. A save is visible to the next tick after its
/// commit; the row stays pending until a tick succeeds, so a crash loses nothing.
pub const DRAIN_POLL: Duration = Duration::from_secs(2);

/// How often the registrations skipped under the released gateway rule are looked for.
pub const REQUEUE_POLL: Duration = Duration::from_secs(300);

/// Spawn the drainer in the background. The task owns its pool clone and stops on shutdown.
pub fn spawn(pool: PgPool) {
    tokio::spawn(async move {
        tokio::select! {
            () = run(pool) => {},
            () = shutdown::signal() => tracing::info!("slot sync drainer stopped"),
        }
    });
}

async fn run(pool: PgPool) {
    tracing::info!("slot sync drainer started");
    let mut requeued_at: Option<Instant> = None;
    loop {
        if requeued_at.is_none_or(|at| at.elapsed() >= REQUEUE_POLL) {
            requeue_all(&pool).await;
            requeued_at = Some(Instant::now());
        }
        drain_all(&pool).await;
        tokio::time::sleep(DRAIN_POLL).await;
    }
}

/// Re-enqueue every active tenant's released skips. Failures are logged and retried next time.
pub async fn requeue_all(pool: &PgPool) {
    let tenants = match store::tenants::active_ids(pool).await {
        Ok(tenants) => tenants,
        Err(error) => {
            tracing::warn!(%error, "slot sync requeue could not list active tenants");
            return;
        }
    };
    for tenant in tenants {
        match slot_sync::requeue_released_skips(pool, tenant).await {
            Ok(0) => {}
            Ok(requeued) => {
                tracing::info!(tenant = %tenant, requeued, "slot sync released skips requeued");
            }
            Err(error) => {
                tracing::warn!(%error, tenant = %tenant, "slot sync requeue failed");
            }
        }
    }
}

/// One pass over every active tenant. Failures are logged and the loop continues.
pub async fn drain_all(pool: &PgPool) {
    let tenants = match store::tenants::active_ids(pool).await {
        Ok(tenants) => tenants,
        Err(error) => {
            tracing::warn!(%error, "slot sync drainer could not list active tenants");
            return;
        }
    };
    for tenant in tenants {
        match slot_sync::drain_pending(pool, tenant, None).await {
            Ok(batch) if !batch.outcomes.is_empty() || !batch.failed.is_empty() => {
                let skipped = batch
                    .outcomes
                    .iter()
                    .filter(|outcome| outcome.skipped)
                    .count();
                let pushed = batch.outcomes.len() - skipped;
                tracing::info!(
                    tenant = %tenant,
                    pushed,
                    skipped,
                    failed = batch.failed.len(),
                    "slot sync drain pass"
                );
            }
            Ok(_) => {}
            Err(error) => {
                tracing::warn!(%error, tenant = %tenant, "slot sync drain failed");
            }
        }
    }
}
