#![forbid(unsafe_code)]
//! The gauge refresh (S06 §5.5): pass after pass, with [`REFRESH_PAUSE`] between two passes, this
//! task reads each active tenant's andon state and outbox sequence into the snapshot that
//! `GET /metrics` renders. A change to a tenant's stop appears by the end of the next full
//! refresh, also when the pass in progress has already read that tenant.
//!
//! It runs in every serving process, because the snapshot belongs to that process: a `schedule`
//! row runs once for the fleet and could not fill it. `serve` is the only mode that answers
//! `/metrics`, so it is the only mode that starts the task.

use std::future::Future;
use std::time::Duration;

use conveyor_api::Metrics;
use sqlx::PgPool;
use tokio::task::{JoinHandle, JoinSet};

use crate::shutdown;

/// The pause between the end of one pass and the start of the next. No pool connection is held
/// during it.
pub const REFRESH_PAUSE: Duration = Duration::from_secs(15);

/// The most one pass may take. Together with the pause it stays well below the 300 s after which
/// an alert rule treats the state as stale. Tenants are read one after another, so this deadline
/// bounds how many active tenants fit in a full refresh.
pub const PASS_DEADLINE: Duration = Duration::from_secs(60);

/// The most one tenant may take inside a pass before the pass goes on to the next tenant.
pub const TENANT_LIMIT: Duration = Duration::from_secs(10);

/// Spawn the refresh in the background. The first pass starts at once; the task stops on
/// shutdown, and a pass in flight is cancelled with it.
pub fn spawn(metrics: Metrics, pool: PgPool) -> JoinHandle<()> {
    let pass = move || {
        let (metrics, pool) = (metrics.clone(), pool.clone());
        async move {
            metrics
                .refresh_gauges(&pool, PASS_DEADLINE, TENANT_LIMIT)
                .await;
        }
    };
    tokio::spawn(async move {
        tokio::select! {
            () = run(REFRESH_PAUSE, pass) => {},
            () = shutdown::signal() => tracing::info!("gauge refresh stopped"),
        }
    })
}

/// One pass at a time, forever. Each pass is a task of its own, so a panic ends that pass and not
/// the loop; the `JoinSet` aborts the pass when the loop itself is dropped.
async fn run<F, Fut>(pause: Duration, mut pass: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = ()> + Send + 'static,
{
    loop {
        let mut running = JoinSet::new();
        running.spawn(pass());
        if let Some(Err(error)) = running.join_next().await {
            tracing::error!(%error, "a gauge refresh pass did not finish");
        }
        tokio::time::sleep(pause).await;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    #[tokio::test]
    async fn a_panicking_pass_does_not_end_the_loop() {
        let started = Arc::new(AtomicU32::new(0));
        let counter = Arc::clone(&started);
        let refresh = tokio::spawn(run(Duration::from_millis(1), move || {
            let earlier = counter.fetch_add(1, Ordering::SeqCst);
            async move { assert_ne!(earlier, 0, "the first pass panics on purpose") }
        }));
        tokio::time::timeout(Duration::from_secs(10), async {
            while started.load(Ordering::SeqCst) < 3 {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        })
        .await
        .expect("passes continue after a panic");
        refresh.abort();
    }
}
