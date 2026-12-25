//! Dedicated closed-unit scenario tests for #1914 (the API readiness route's latency, honest
//! failure and probe headroom) and #1917 P1 (readiness inside the 1 s probe budget), carried by
//! gap unit #3422. The successor tests (`crates/api/tests/readiness_probe.rs`) stay untouched
//! under the owner ruling of 2026-12-22; these tests exercise the served route end to end.
//!
//! @verify=api-readiness-bounded
//! @verify=api-readiness-fails-on-a-dead-dependency
//! @verify=api-readiness-probe-headroom
//! @verify=readiness-probe-budget

use crate::support;

use std::time::{Duration, Instant};

use conveyor_store::worker_heartbeat;

async fn install_fresh_heartbeat(pg: &support::Pg) {
    worker_heartbeat::record(&pg.runtime)
        .await
        .expect("record a fresh worker heartbeat");
}

async fn warm_probe(running: &support::Running) {
    let response = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the warm-up readiness probe");
    assert_eq!(response.status(), 200, "a healthy warm-up must be ready");
}

async fn running_with_fresh_worker() -> (support::Pg, support::Running) {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    install_fresh_heartbeat(&pg).await;
    let running = support::Running::start(&pg).await;
    warm_probe(&running).await;
    (pg, running)
}

/// @verify=api-readiness-bounded
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn readiness_answers_twenty_calls_below_the_latency_budget() {
    let (_pg, running) = running_with_fresh_worker().await;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(1))
        .build()
        .expect("the probe client");
    let mut durations = Vec::with_capacity(20);
    for probe in 0..20 {
        let started = Instant::now();
        let response = client
            .get(format!("{}/health/ready", running.base()))
            .send()
            .await
            .unwrap_or_else(|error| panic!("probe {probe}: no answer within 1 s: {error}"));
        durations.push(started.elapsed());
        assert_eq!(
            response.status(),
            200,
            "probe {probe}: readiness answered {}",
            response.status()
        );
    }
    durations.sort();
    let p95 = durations[18];
    assert!(
        p95 < Duration::from_millis(300),
        "the 95th percentile was {p95:?}, above the 300 ms budget"
    );
}

/// @verify=api-readiness-fails-on-a-dead-dependency
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_dead_database_fails_readiness() {
    let (_pg, running) = running_with_fresh_worker().await;
    running.state.pool.close().await;
    let response = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the readiness probe");
    assert_eq!(
        response.status(),
        503,
        "a dead database must answer a typed 503, not 200"
    );
    assert!(
        !response.status().is_success(),
        "a dead dependency must never be reported ready"
    );
}

/// @verify=api-readiness-probe-headroom
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn repeated_probes_stay_well_inside_the_probe_timeout() {
    let (_pg, running) = running_with_fresh_worker().await;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(1))
        .build()
        .expect("the probe client");
    let mut slowest = Duration::ZERO;
    for probe in 0..20 {
        let started = Instant::now();
        let response = client
            .get(format!("{}/health/ready", running.base()))
            .send()
            .await
            .unwrap_or_else(|error| {
                panic!("probe {probe} was killed by the 1 s probe timeout: {error}")
            });
        let elapsed = started.elapsed();
        slowest = slowest.max(elapsed);
        assert_eq!(
            response.status(),
            200,
            "probe {probe}: readiness must stay 200"
        );
    }
    assert!(
        slowest < Duration::from_millis(750),
        "the slowest probe took {slowest:?}, leaving less than a quarter of the 1 s probe budget"
    );
}

/// @verify=readiness-probe-budget
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_probe_answers_200_inside_the_one_second_budget() {
    let (_pg, running) = running_with_fresh_worker().await;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(1))
        .build()
        .expect("the probe client");
    for probe in 0..20 {
        let started = Instant::now();
        let response = client
            .get(format!("{}/health/ready", running.base()))
            .send()
            .await
            .unwrap_or_else(|error| panic!("probe {probe} exceeded the 1 s probe budget: {error}"));
        let elapsed = started.elapsed();
        assert_eq!(
            response.status(),
            200,
            "probe {probe}: readiness must answer 200"
        );
        assert!(
            elapsed < Duration::from_secs(1),
            "probe {probe} took {elapsed:?}, over the 1 s probe budget"
        );
    }
}
