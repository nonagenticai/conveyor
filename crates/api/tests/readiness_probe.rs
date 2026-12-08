//! #1918: the readiness action-surface sweep is cached off the probe path.
//!
//! The handler's decision is small and is exercised through the cache type it consults:
//! `fresh()` → answer from the cache; stale → claim the single refresh slot, spawn the sweep,
//! and answer with `last()` while it runs. These tests pin the three decisions offline.

use std::time::{Duration, Instant};

use conveyor_api::routes::health::{READINESS_TTL, ReadinessCache};

/// @verify=READYCACHE.1
#[test]
fn a_fresh_cached_sweep_serves_readiness() {
    let cache = ReadinessCache::new();
    let now = Instant::now();
    cache.store_at(now, Ok(()));

    assert_eq!(cache.fresh_at(now, READINESS_TTL), Some(Ok(())));
    assert_eq!(
        cache.fresh_at(now + Duration::from_secs(29), READINESS_TTL),
        Some(Ok(()))
    );
}

/// @verify=READYCACHE.2
#[test]
fn an_expired_cache_answers_without_blocking_on_one_refresh() {
    let cache = ReadinessCache::new();
    let now = Instant::now();
    cache.store_at(now - Duration::from_secs(31), Ok(()));

    // Expired: the handler answers with the last result while one refresh is claimed.
    assert_eq!(cache.fresh_at(now, READINESS_TTL), None);
    assert_eq!(cache.last(), Some(Ok(())));
    assert!(
        cache.begin_refresh(),
        "the first stale probe claims the refresh slot"
    );
    assert!(
        !cache.begin_refresh(),
        "a second probe must not start a second sweep"
    );
    cache.end_refresh();
    assert!(
        cache.begin_refresh(),
        "the slot frees when the sweep completes"
    );
    cache.end_refresh();
}

/// @verify=READYCACHE.3
#[test]
fn a_stored_failure_is_not_masked() {
    let cache = ReadinessCache::new();
    cache.store(Err("the action surface is not ready: tenant x".to_owned()));

    assert_eq!(
        cache.fresh(),
        Some(Err("the action surface is not ready: tenant x".to_owned()))
    );
    assert_eq!(
        cache.last(),
        Some(Err("the action surface is not ready: tenant x".to_owned()))
    );
}
