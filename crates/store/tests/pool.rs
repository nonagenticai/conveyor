//! The process pool caps (#3009).
//!
//! `cargo test -p conveyor-store --test pool -- --nocapture`.

#[path = "../../../apps/server/tests/common/mod.rs"]
mod common;

use std::time::Duration;

use conveyor_store as store;

/// @verify=REFRESH.3 — `connect_bounded` caps the pool at the configured small bound, keeps the
/// shared acquire timeout and leaves the shared defaults untouched.
#[tokio::test]
async fn bounded_pool_caps_connections() {
    let db = common::TestDb::fresh().await;

    for bound in [2u32, 4u32] {
        let pool = store::connect_bounded(&db.runtime_url, bound)
            .await
            .expect("connect the bounded pool");
        assert_eq!(
            pool.options().get_max_connections(),
            bound,
            "the pool carries the configured small bound"
        );
        assert_eq!(
            pool.options().get_acquire_timeout(),
            store::ACQUIRE_TIMEOUT,
            "the bounded pool keeps the shared acquire timeout"
        );
        assert_ne!(
            bound,
            store::MAX_CONNECTIONS,
            "the bound is small, never the shared default"
        );
        pool.close().await;
    }

    let shared_default = store::MAX_CONNECTIONS;
    let shared_acquire = store::ACQUIRE_TIMEOUT;
    assert_eq!(shared_default, 10, "the shared default is not raised");
    assert_eq!(
        shared_acquire,
        Duration::from_secs(5),
        "the shared acquire timeout is not raised"
    );
}
