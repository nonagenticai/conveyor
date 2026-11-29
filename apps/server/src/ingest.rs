#![forbid(unsafe_code)]
//! `procedure.ingest` — convert a recorded SOP source and land its draft set.
//!
//! The job is the worker half of the procedure-intake action: the action records the source as a
//! `governed_asset(kind='sop_source')` and enqueues; this job runs the converter and lands the
//! draft SOP judge and the draft executable process. Both land **unpublished** — publishing is a
//! human gate (`processes.publish`), never this job.
//!
//! The converter reads and writes tenant rows, so it runs inside the same tenant-scoped
//! transaction every action handler receives ([`conveyor_store::begin_scoped`] sets
//! `app.current_tenant`, the single mechanism RLS trusts). A job that opened a bare
//! `pool.begin()` would see an empty tenant.

use conveyor_actions::procedure::ingest::{IngestJobIn, run_ingest_job};
use conveyor_store::TenantId;
use sqlx::PgPool;

use crate::worker::JobFailure;

/// Run one queued ingest job. The action's `IngestJobIn` is the whole payload.
pub async fn run(
    pool: &PgPool,
    tenant: TenantId,
    payload: &serde_json::Value,
) -> Result<(), JobFailure> {
    let input: IngestJobIn = serde_json::from_value(payload.clone())
        .map_err(|error| JobFailure::permanent(format!("ingest payload: {error}")))?;
    let mut tx = conveyor_store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    match run_ingest_job(&mut tx, tenant, input).await {
        Ok(_) => tx
            .commit()
            .await
            .map_err(|error| JobFailure::retryable(format!("commit: {error}"))),
        Err(error) if error.retryable => {
            let _ = tx.rollback().await;
            Err(JobFailure::retryable(format!("converter: {}", error.error)))
        }
        Err(error) => {
            let _ = tx.rollback().await;
            Err(JobFailure::permanent(format!("ingest: {}", error.error)))
        }
    }
}
