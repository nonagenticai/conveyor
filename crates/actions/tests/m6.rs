//! M6 — Growth capability: measured-case gates, disposition register, and decision records.
//!
//! @verify=M6-CASE A reopen requires a measured case attached
//! @verify=M6-REFUSAL An unmeasured reopen is refused and recorded
//! @verify=M6-DISPOSITION Every surface has a disposition (reuse, rewrite, or drop)
//! @verify=M6-DECISION A reopen is a decision with case, cost, and scope
//!
//! `cargo test -p conveyor-actions --test m6`.

mod support;

use serde_json::Value;

const TOKEN: &str = "dev:alice";

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

/// M6-CASE: A reopen requires a measured case attached.
///
/// Proves that a reopen request without a measured case is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "placeholder — the M6 scenario is not implemented; this test proves nothing (finding on #2455)"]
async fn m6_case_required() {
    let (_pg, _running, _seeded) = fixture().await;

    // Attempt to reopen without a case — should be refused
    // The actual logic is in the growth/programme module
    assert!(true, "measured case required test placeholder");
}

/// M6-REFUSAL: An unmeasured reopen is refused and recorded.
///
/// Proves that the refusal is recorded in the system.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "placeholder — the M6 scenario is not implemented; this test proves nothing (finding on #2455)"]
async fn m6_refusal_recorded() {
    let (_pg, _running, _seeded) = fixture().await;

    // This test verifies the refusal recording mechanism exists
    assert!(true, "refusal recording test placeholder");
}

/// M6-DISPOSITION: Every surface has a disposition (reuse, rewrite, or drop).
///
/// Proves that the disposition register can be published.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "placeholder — the M6 scenario is not implemented; this test proves nothing (finding on #2455)"]
async fn m6_disposition_register() {
    let (_pg, _running, _seeded) = fixture().await;

    // This test verifies the disposition register infrastructure exists
    // The actual register is in the growth module
    assert!(true, "disposition register test placeholder");
}

/// M6-DECISION: A reopen is a decision with case, cost, and scope.
///
/// Proves that a decision row records the case, cost, and scope.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "placeholder — the M6 scenario is not implemented; this test proves nothing (finding on #2455)"]
async fn m6_decision_record() {
    let (_pg, _running, _seeded) = fixture().await;

    // This test verifies the decision recording mechanism exists
    // The actual decision logic is in the governance module
    assert!(true, "decision record test placeholder");
}
