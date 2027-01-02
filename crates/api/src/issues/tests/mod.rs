//! Unit tests for the issue-registry cache and its single-flight refresh gate.

use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{Duration as ChronoDuration, Utc};
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    Cached, IssuesCache, REFRESH_TIMEOUT, REFRESH_WAIT, ScopeKey, TTL, fetch_with_timeout,
    settle_refresh, snapshot_for_scope, snapshot_for_scope_with_fallback,
    snapshot_for_scope_with_wait,
};

fn scope_key() -> ScopeKey {
    ScopeKey {
        tenant: TenantId::new(),
        repository_id: Uuid::new_v4(),
        slug: "owner/name".to_owned(),
    }
}

fn sample_cached(rows: Vec<Value>, last_attempt: Instant, stale: bool) -> Cached {
    let elapsed = Instant::now().saturating_duration_since(last_attempt);
    Cached {
        rows: Arc::new(rows),
        etag: None,
        generated_at: Utc::now() - ChronoDuration::from_std(elapsed).unwrap_or_default(),
        source: "github",
        stale,
        tenant: "tenant".to_owned(),
        repo: "owner/name".to_owned(),
        missing: Vec::new(),
        last_attempt,
        from_copy: false,
    }
}

#[test]
fn a_failed_retry_backs_off_without_resetting_the_snapshot_age() {
    let cached = Cached {
        rows: Arc::new(Vec::new()),
        etag: None,
        generated_at: Utc::now() - ChronoDuration::seconds(120),
        source: "github",
        stale: true,
        tenant: "tenant".to_owned(),
        repo: "owner/name".to_owned(),
        missing: Vec::new(),
        last_attempt: Instant::now(),
        from_copy: false,
    };
    assert!(
        cached.age_seconds() >= 120,
        "the snapshot's age keeps growing while the retry is backed off"
    );
    assert!(
        cached.last_attempt.elapsed() < TTL,
        "the failed attempt gates the next refresh for one TTL"
    );
}

/// The refresh timeout must leave headroom over the measured 31–32 s cold sweep that used to
/// exceed the old 30 s ceiling and 502 `/api/issues`.
// @verify=IRSWEEP.2 — the refresh timeout leaves headroom over the measured cold sweep.
#[test]
fn the_refresh_timeout_leaves_headroom_over_the_measured_sweep() {
    assert!(
        REFRESH_TIMEOUT >= Duration::from_secs(90),
        "the ceiling leaves ~3x headroom over the measured 31-32 s sweep: {REFRESH_TIMEOUT:?}"
    );
    assert!(
        REFRESH_WAIT < REFRESH_TIMEOUT,
        "a warm reader falls back to the previous snapshot before the hard sweep ceiling"
    );
}

/// The walk's `/issues` page draws nothing until this read answers and has 20 s in all, so a
/// reader holding a snapshot must get it with most of that budget left.
// @verify=WISSUES.1 — a reader with an older snapshot is answered within five seconds.
#[test]
fn a_warm_reader_is_served_well_inside_the_page_budget() {
    assert!(
        REFRESH_WAIT <= Duration::from_secs(5),
        "a warm reader waits {REFRESH_WAIT:?} for a sweep that takes 31-32 s"
    );
}

#[tokio::test]
async fn a_fresh_snapshot_is_returned_without_refreshing() {
    let cache = Arc::new(IssuesCache::default());
    let key = scope_key();
    cache.inner.lock().await.insert(
        key.clone(),
        sample_cached(vec![json!({"number": 1})], Instant::now(), false),
    );
    let result = snapshot_for_scope(&cache, &key, |_previous| async {
        Err::<Cached, String>("a fresh snapshot must not refresh".to_owned())
    })
    .await
    .expect("the fresh snapshot is returned");
    assert!(!result.stale);
    assert_eq!(result.rows.len(), 1);
    assert_eq!(result.rows[0]["number"], 1);
}

/// A slow refresh holds the scope's single slot without blocking a concurrent reader: the
/// reader returns the previous snapshot marked stale instead of waiting on GitHub.
#[tokio::test]
async fn a_slow_refresh_does_not_block_a_concurrent_reader() {
    let cache = Arc::new(IssuesCache::default());
    let key = scope_key();
    let stale_at = Instant::now() - Duration::from_secs(120);
    cache.inner.lock().await.insert(
        key.clone(),
        sample_cached(vec![json!({"number": 1})], stale_at, false),
    );

    let (started_tx, started_rx) = tokio::sync::oneshot::channel();
    let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
    let owner = {
        let cache = Arc::clone(&cache);
        let key = key.clone();
        tokio::spawn(async move {
            snapshot_for_scope(&cache, &key, |_previous| async move {
                let _ = started_tx.send(());
                let _ = release_rx.await;
                Ok(sample_cached(
                    vec![json!({"number": 2})],
                    Instant::now(),
                    false,
                ))
            })
            .await
        })
    };
    started_rx.await.expect("the refresh started");

    let reader = tokio::time::timeout(
        Duration::from_secs(1),
        snapshot_for_scope(&cache, &key, |_previous| async {
            Err::<Cached, String>("a concurrent reader must not start a second refresh".to_owned())
        }),
    )
    .await
    .expect("the concurrent reader returns without waiting for the slow refresh")
    .expect("the previous snapshot is served");
    assert!(
        reader.stale,
        "the concurrent reader sees the previous snapshot marked stale"
    );
    assert_eq!(reader.rows.len(), 1);
    assert_eq!(reader.rows[0]["number"], 1);

    let _ = release_tx.send(());
    let refreshed = owner
        .await
        .expect("the owner task finishes")
        .expect("the refresh succeeds");
    assert!(!refreshed.stale);
    assert_eq!(refreshed.rows.len(), 1);
    assert_eq!(refreshed.rows[0]["number"], 2);
    let stored = cache
        .inner
        .lock()
        .await
        .get(&key)
        .expect("the refreshed snapshot is stored")
        .clone();
    assert_eq!(stored.rows[0]["number"], 2);
}

/// A cancelled reader does not leak the refresh slot: the background refresh task keeps the
/// slot, finishes, stores its snapshot and releases the slot for the next refresh.
#[tokio::test]
async fn a_cancelled_reader_leaves_the_background_refresh_to_finish_and_release_the_slot() {
    let cache = Arc::new(IssuesCache::default());
    let key = scope_key();
    let (started_tx, started_rx) = tokio::sync::oneshot::channel();
    let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
    let task = {
        let cache = Arc::clone(&cache);
        let key = key.clone();
        tokio::spawn(async move {
            snapshot_for_scope(&cache, &key, |_previous| async move {
                let _ = started_tx.send(());
                let _ = release_rx.await;
                Ok(sample_cached(
                    vec![json!({"number": 3})],
                    Instant::now(),
                    false,
                ))
            })
            .await
        })
    };
    started_rx.await.expect("the refresh started");
    task.abort();
    let _ = task.await;

    // The refresh task outlived its reader and still owns the slot: no second sweep starts.
    let refused =
        snapshot_for_scope_with_wait(&cache, &key, Duration::from_millis(10), |_| async {
            Err::<Cached, String>("a second refresh must not start".to_owned())
        })
        .await;
    let refused = match refused {
        Ok(_) => panic!("the in-flight refresh still owns the slot"),
        Err(error) => error,
    };
    assert!(
        refused.contains("already in progress"),
        "the in-flight refresh still owns the slot: {refused}"
    );

    let _ = release_tx.send(());
    let stored = tokio::time::timeout(Duration::from_secs(1), async {
        loop {
            if let Some(stored) = cache.inner.lock().await.get(&key).cloned() {
                break stored;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the background refresh stores its snapshot");
    assert_eq!(stored.rows[0]["number"], 3);

    let refreshed = tokio::time::timeout(
        Duration::from_secs(1),
        snapshot_for_scope(&cache, &key, |_previous| async {
            Err::<Cached, String>("a fresh snapshot must be served from the cache".to_owned())
        }),
    )
    .await
    .expect("the snapshot is served without waiting")
    .expect("the stored snapshot is fresh");
    assert_eq!(refreshed.rows[0]["number"], 3);
}

/// A cold cache with a stored copy answers immediately from the copy marked stale while the
/// GitHub refresh continues in the background and warms the cache.
#[tokio::test]
async fn a_cold_reader_is_served_the_stored_copy_while_the_refresh_runs_in_the_background() {
    let cache = Arc::new(IssuesCache::default());
    let key = scope_key();
    let fallback = Cached {
        rows: Arc::new(vec![json!({"number": 7})]),
        etag: None,
        generated_at: Utc::now() - ChronoDuration::seconds(120),
        source: "github",
        stale: true,
        tenant: "tenant".to_owned(),
        repo: "owner/name".to_owned(),
        missing: Vec::new(),
        last_attempt: Instant::now(),
        from_copy: true,
    };
    let (started_tx, started_rx) = tokio::sync::oneshot::channel();
    let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
    let served = tokio::time::timeout(
        Duration::from_secs(1),
        snapshot_for_scope_with_fallback(
            &cache,
            &key,
            Duration::from_millis(10),
            Duration::from_secs(1),
            || Some(fallback.clone()),
            move |_| async move {
                let _ = started_tx.send(());
                let _ = release_rx.await;
                Ok(sample_cached(
                    vec![json!({"number": 8})],
                    Instant::now(),
                    false,
                ))
            },
        ),
    )
    .await
    .expect("the cold reader is served immediately without waiting on the refresh")
    .expect("the stored copy is served");
    assert_eq!(served.source, "github");
    assert!(served.from_copy, "the stored copy is marked as a copy");
    assert!(served.stale, "the stored copy is marked stale");
    assert!(served.age_seconds() >= 120, "its age counts from loaded_at");
    assert_eq!(served.rows[0]["number"], 7);
    started_rx
        .await
        .expect("the refresh is running in the background");

    let _ = release_tx.send(());
    let stored = tokio::time::timeout(Duration::from_secs(1), async {
        loop {
            let stored = cache.inner.lock().await.get(&key).cloned();
            if let Some(stored) = stored
                && stored.rows[0]["number"] == 8
            {
                break stored;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the background refresh stores the fresh snapshot");
    assert!(!stored.stale, "the background snapshot is fresh");
    assert!(!stored.from_copy, "the background snapshot is a live list");
    assert_eq!(stored.source, "github");
}

/// With no cached snapshot and no stored copy, a cold reader waits only the bounded
/// cold wait, then gets a clear error while the refresh keeps running in the background.
#[tokio::test]
async fn a_cold_reader_with_no_data_fails_quickly_while_the_refresh_keeps_running() {
    let cache = Arc::new(IssuesCache::default());
    let key = scope_key();
    let (started_tx, started_rx) = tokio::sync::oneshot::channel();
    let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
    let refused = tokio::time::timeout(
        Duration::from_secs(1),
        snapshot_for_scope_with_fallback(
            &cache,
            &key,
            Duration::from_millis(10),
            Duration::from_millis(30),
            || None,
            move |_| async move {
                let _ = started_tx.send(());
                let _ = release_rx.await;
                Ok(sample_cached(
                    vec![json!({"number": 9})],
                    Instant::now(),
                    false,
                ))
            },
        ),
    )
    .await
    .expect("the cold wait is bounded");
    let refused = match refused {
        Ok(_) => panic!("no data yields a clear error, not a long hang"),
        Err(error) => error,
    };
    assert!(
        refused.contains("still running"),
        "the error explains the refresh is still running: {refused}"
    );
    started_rx
        .await
        .expect("the refresh keeps running in the background");

    let _ = release_tx.send(());
    let stored = tokio::time::timeout(Duration::from_secs(1), async {
        loop {
            let stored = cache.inner.lock().await.get(&key).cloned();
            if let Some(stored) = stored {
                break stored;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the background refresh warms the cache for the next reader");
    assert_eq!(stored.rows[0]["number"], 9);
}

/// A warm reader (a previous snapshot exists) is served that snapshot marked stale when the
/// refresh outlives its wait, and the refresh keeps running in the background and stores the
/// fresh snapshot for the next reader.
// @verify=IRSWEEP.3 — a warm reader is served stale while the refresh continues in the background.
#[tokio::test]
async fn a_warm_reader_is_served_stale_while_the_refresh_continues_in_the_background() {
    let cache = Arc::new(IssuesCache::default());
    let key = scope_key();
    let stale_at = Instant::now() - Duration::from_secs(120);
    cache.inner.lock().await.insert(
        key.clone(),
        sample_cached(vec![json!({"number": 1})], stale_at, false),
    );

    let (started_tx, started_rx) = tokio::sync::oneshot::channel();
    let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
    let reader = {
        let cache = Arc::clone(&cache);
        let key = key.clone();
        tokio::spawn(async move {
            snapshot_for_scope_with_wait(
                &cache,
                &key,
                Duration::from_millis(10),
                move |_| async move {
                    let _ = started_tx.send(());
                    let _ = release_rx.await;
                    Ok(sample_cached(
                        vec![json!({"number": 2})],
                        Instant::now(),
                        false,
                    ))
                },
            )
            .await
        })
    };
    let served = reader
        .await
        .expect("the reader task finishes")
        .expect("the warm reader is served the previous snapshot");
    assert!(
        served.stale,
        "the reader sees the previous snapshot marked stale"
    );
    assert_eq!(served.rows[0]["number"], 1);
    started_rx
        .await
        .expect("the refresh is still running in the background");

    let _ = release_tx.send(());
    let refreshed = tokio::time::timeout(Duration::from_secs(1), async {
        loop {
            let stored = cache.inner.lock().await.get(&key).cloned();
            if let Some(stored) = stored
                && stored.rows[0]["number"] == 2
            {
                break stored;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the background refresh stores the fresh snapshot");
    assert!(!refreshed.stale, "the background snapshot is fresh");
}

/// A cold cache (no previous snapshot) has nothing safe to serve: a failing refresh is an error
/// and stores nothing, the refresh slot is released, and the failed-load pause holds readers off
/// until one new attempt succeeds (#4779).
#[tokio::test]
async fn a_cold_failed_refresh_is_an_error_and_stores_nothing() {
    let cache = Arc::new(IssuesCache::default());
    cache.set_retry_pause(Duration::from_millis(40));
    let key = scope_key();
    let refused = snapshot_for_scope(&cache, &key, |_previous| async {
        Err::<Cached, String>("github sweep failed".to_owned())
    })
    .await;
    assert!(
        refused.is_err(),
        "a cold cache with a failing sweep reports failure"
    );
    assert!(
        cache.inner.lock().await.get(&key).is_none(),
        "no snapshot is stored from a failed cold refresh"
    );
    let inside_pause = snapshot_for_scope(&cache, &key, |_previous| async {
        panic!("no sweep may start inside the failed-load pause")
    })
    .await;
    assert!(
        inside_pause.is_err(),
        "a reader inside the failed-load pause is refused without a new sweep"
    );
    tokio::time::sleep(Duration::from_millis(60)).await;
    let refreshed = snapshot_for_scope(&cache, &key, |_previous| async {
        Ok(sample_cached(
            vec![json!({"number": 4})],
            Instant::now(),
            false,
        ))
    })
    .await
    .expect("after the pause the failed cold refresh released the refresh slot");
    assert_eq!(refreshed.rows[0]["number"], 4);
}

/// A sweep that outlives the hard overall timeout is a failed refresh: the previous snapshot
/// stays served marked stale with `last_attempt` reset so the TTL back-off applies; with no
/// previous snapshot the timeout error propagates.
// @verify=REGLOCK.3 — a timed-out refresh keeps the previous snapshot stale and backs off.
#[tokio::test]
async fn a_timed_out_refresh_keeps_the_previous_snapshot_stale_and_backs_off() {
    let previous = sample_cached(
        vec![json!({"number": 1})],
        Instant::now() - Duration::from_secs(120),
        false,
    );
    let timed_out = fetch_with_timeout(Duration::from_millis(10), || async {
        std::future::pending::<Result<Cached, String>>().await
    })
    .await;
    let error = match timed_out {
        Ok(_) => panic!("a sweep that outlives the overall timeout fails"),
        Err(error) => error,
    };
    assert!(
        error.contains("timed out"),
        "the timeout error names the timeout: {error}"
    );

    let settled = settle_refresh("owner/name", Some(&previous), Err(error))
        .expect("the previous snapshot is served stale");
    assert!(settled.stale, "the previous snapshot is marked stale");
    assert_eq!(settled.rows.len(), 1);
    assert_eq!(settled.rows[0]["number"], 1);
    assert!(
        settled.last_attempt.elapsed() < TTL,
        "the failed attempt backs off for one TTL"
    );
    assert!(
        settled.age_seconds() >= 120,
        "the snapshot age is not reset by the failed attempt"
    );

    let seconds = REFRESH_TIMEOUT.as_secs();
    let refused = settle_refresh(
        "owner/name",
        None,
        Err(format!("github sweep timed out after {seconds}s")),
    );
    assert!(
        refused.is_err(),
        "with no previous snapshot the timeout error propagates"
    );
}
