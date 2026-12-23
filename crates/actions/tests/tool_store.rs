//! T13 — the job storage adapter opens MinIO only through the tenant's sealed credential
//! profile (SPEC_V2 §11.10; finding `v1-p1110-1`; issue #2092, #3133).
//!
//! @verify=TOOL.14
//!
//! The adapter reads no process-environment endpoint or credentials. With process-env S3
//! variables set to sentinel values and no sealed profile in the tenant, opening the store must
//! answer the configuration error `StorageError::Unavailable` — the same error the `storage.*`
//! actions map to `503 storage_unavailable` — and must not construct any store.

use crate::support;

use conveyor_actions::storage::{JobStorage, StorageError};
use conveyor_store as store;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_endpoint_refuses_instead_of_falling_back_to_memory() {
    // Sentinel environment credentials: a fallback would find them and build an endpoint-backed
    // store bound for 127.0.0.1:1. The tenant has no sealed profile, so the adapter must still
    // refuse rather than use them.
    support::set_env("CONVEYOR_S3_ENDPOINT", "http://127.0.0.1:1");
    support::set_env("CONVEYOR_S3_ACCESS_KEY", "AKIA-ENV-SENTINEL");
    support::set_env("CONVEYOR_S3_SECRET_KEY", "env-sentinel-value");
    support::set_env("CONVEYOR_S3_BUCKET", "env-sentinel-bucket");

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the tenant read");
    let opened = JobStorage::open_for_tenant(&mut tx, seeded.tenant).await;
    let _ = tx.rollback().await;
    match opened {
        Err(StorageError::Unavailable) => {}
        other => panic!("no sealed profile must be a configuration error, got {other:?}"),
    }
}
