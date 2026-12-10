//! T13 — the storage store refuses to open when no endpoint is configured, rather than falling
//! back to memory (SPEC_V2 §11.10; finding `v1-p1110-1`; issue #2092).
//!
//! @verify=TOOL.14
//!
//! The only route to an in-memory backend is an explicit `CONVEYOR_S3_BACKEND=memory` (a test
//! convenience). With every store variable cleared, opening the store must answer the
//! configuration error `StorageError::Unavailable` — the same error the `storage.*` actions map
//! to `503 storage_unavailable` — and must not construct any store.

use conveyor_actions::storage::{JobStorage, StorageError};

/// The variables the object-store builder reads to select a destination (or the test backend).
const STORE_ENV: &[&str] = &[
    "CONVEYOR_S3_BACKEND",
    "CONVEYOR_S3_ENDPOINT",
    "CONVEYOR_S3_ACCESS_KEY",
    "CONVEYOR_S3_SECRET_KEY",
    "CONVEYOR_S3_BUCKET",
    "CONVEYOR_S3_REGION",
];

#[test]
fn no_endpoint_refuses_instead_of_falling_back_to_memory() {
    // This test binary holds one test, so clearing the process environment cannot race another
    // test. Edition 2024 makes `remove_var` unsafe; the safety condition is no concurrent
    // environment access, which holds here.
    for key in STORE_ENV {
        // SAFETY: single-test binary; nothing else reads or writes the environment.
        unsafe { std::env::remove_var(*key) };
    }

    assert!(
        JobStorage::from_env().is_none(),
        "no endpoint must construct no store — in-memory or otherwise"
    );

    match JobStorage::open() {
        Err(StorageError::Unavailable) => {}
        other => panic!("no endpoint must be a configuration error, got {other:?}"),
    }
}
