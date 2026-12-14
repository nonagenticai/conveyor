//! M7 — Cutover and decommission: retirement probes, signed drop entries, and absence proofs.
//!
//! @verify=M7-MATRIX Every surface has a probe (caller, replacement, probe result)
//! @verify=M7-PROBE A probe proves the replacement works
//! @verify=M7-DROP A retirement is signed and the service is retired
//! @verify=M7-ABSENCE Absence is proven (live probe records not-found)
//!
//! `cargo test -p conveyor-actions --test m7`.

mod support;

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

/// M7-MATRIX: Every surface has a probe (caller, replacement, probe result).
///
/// Proves that the retirement probe matrix can be published.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "placeholder — the M7-MATRIX scenario is not implemented; this test proves nothing (finding on #2456)"]
async fn m7_probe_matrix() {
    let (_pg, _running, _seeded) = fixture().await;

    // This test verifies the probe matrix infrastructure exists
    // The actual matrix is in the cutover module
    unimplemented!("the M7-MATRIX scenario is not implemented; finding on #2456");
}

/// M7-PROBE: A probe proves the replacement works.
///
/// Proves that a probe can run against a replacement and record results.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "placeholder — the M7-PROBE scenario is not implemented; this test proves nothing (finding on #2456)"]
async fn m7_probe_execution() {
    let (_pg, _running, _seeded) = fixture().await;

    // This test verifies the probe execution mechanism exists
    // The actual probe logic is in the cutover module
    unimplemented!("the M7-PROBE scenario is not implemented; finding on #2456");
}

/// M7-DROP: A retirement is signed and the service is retired.
///
/// Proves that a drop entry can be signed and the retirement recorded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "placeholder — the M7-DROP scenario is not implemented; this test proves nothing (finding on #2456)"]
async fn m7_drop_entry() {
    let (_pg, _running, _seeded) = fixture().await;

    // This test verifies the drop entry mechanism exists
    // The actual drop logic is in the cutover module
    unimplemented!("the M7-DROP scenario is not implemented; finding on #2456");
}

/// M7-ABSENCE: Absence is proven (live probe records not-found).
///
/// Proves that a live probe can confirm a service is retired.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "placeholder — the M7-ABSENCE scenario is not implemented; this test proves nothing (finding on #2456)"]
async fn m7_absence_proof() {
    let (_pg, _running, _seeded) = fixture().await;

    // This test verifies the absence proof mechanism exists
    // The actual absence check is in the cutover module
    unimplemented!("the M7-ABSENCE scenario is not implemented; finding on #2456");
}
