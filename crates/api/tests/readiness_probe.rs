//! #1918: the readiness action-surface sweep is cached off the probe path, keyed by the
//! approved action registry's fingerprint. #1465's contract still holds: a registry change is
//! never served from the cache — the probe re-sweeps and reports a surface that cannot resolve.

use std::time::{Duration, Instant};

use conveyor_api::routes::health::{READINESS_TTL, ReadinessCache};

/// @verify=READYCACHE.1
#[test]
fn a_fresh_cached_sweep_serves_readiness() {
    let cache = ReadinessCache::new();
    let now = Instant::now();
    cache.store_at("7:2026-12-08".to_owned(), now, Ok(()));

    assert_eq!(
        cache.fresh_at("7:2026-12-08", now, READINESS_TTL),
        Some(Ok(()))
    );
    assert_eq!(
        cache.fresh_at("7:2026-12-08", now + Duration::from_secs(29), READINESS_TTL),
        Some(Ok(()))
    );
    // A registry change (a new fingerprint) is never served from the cache.
    assert_eq!(cache.fresh_at("8:2026-12-08", now, READINESS_TTL), None);
}

/// @verify=READYCACHE.2
#[test]
fn an_expired_cache_answers_without_blocking_on_one_refresh() {
    let cache = ReadinessCache::new();
    let now = Instant::now();
    cache.store_at(
        "7:2026-12-08".to_owned(),
        now - Duration::from_secs(31),
        Ok(()),
    );

    assert_eq!(cache.fresh_at("7:2026-12-08", now, READINESS_TTL), None);
    assert!(
        cache.matches("7:2026-12-08"),
        "the unchanged registry is still the cached one"
    );
    assert!(
        !cache.matches("8:2026-12-08"),
        "a changed registry is not the cached one"
    );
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
    cache.store(
        "7:2026-12-08".to_owned(),
        Err("the action surface is not ready: tenant x".to_owned()),
    );

    assert_eq!(
        cache.fresh("7:2026-12-08"),
        Some(Err("the action surface is not ready: tenant x".to_owned()))
    );
    assert_eq!(
        cache.last(),
        Some(Err("the action surface is not ready: tenant x".to_owned()))
    );
}
