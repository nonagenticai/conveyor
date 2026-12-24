//! Gap-unit key binding tests (#3491, wave2-closures P3 — #3142 T20).
//!
//! These dedicated tests bind the original scenario keys (T20P1.1, T20P1.2, T20P1.3,
//! T20P2.1, T20P2.2, T20P3.1, T20P3.2) to the executed offline verifier
//! `scripts/ci/tests/t20_closure_evidence.sh`. Each test runs the verifier for its scenario
//! key; the verifier asserts the committed closure receipts and read-backs under
//! `docs/evidence/t20/closure/` together with the T20 plan and manifest files, including the
//! negative fixture that proves the scenario's refusal. No successor test was edited to carry
//! these tags (strict owner ruling 2026-12-22: no legacy tagging of successor keys on
//! existing tests).

use std::path::Path;
use std::process::Command;

fn run_t20_closure_evidence(key: &str) {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = Command::new("bash")
        .arg("scripts/ci/tests/t20_closure_evidence.sh")
        .arg(key)
        .current_dir(&repo_root)
        .output()
        .unwrap_or_else(|e| panic!("failed to run t20_closure_evidence.sh for {key}: {e}"));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "t20_closure_evidence.sh {key} failed (exit {:?})\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status.code()
    );
    assert!(
        stdout.contains(&format!("ok: {key}")),
        "t20_closure_evidence.sh {key} succeeded without `ok: {key}`\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
}

/// @verify=T20P1.1 — the T20 web destinations are proven by an executed Playwright run.
#[test]
fn t20p1_1_executed_playwright_web_proof() {
    run_t20_closure_evidence("T20P1.1");
}

/// @verify=T20P1.2 — the three T20 migrations are read back from the live Postgres forward-only.
#[test]
fn t20p1_2_closure_evidence() {
    run_t20_closure_evidence("T20P1.2");
}

/// @verify=T20P1.3 — the executed T20 acceptance suite and the U2 HTTP refusal are recorded.
#[test]
fn t20p1_3_closure_evidence() {
    run_t20_closure_evidence("T20P1.3");
}

/// @verify=T20P2.1 — each of the 17 expected outputs records its live artefact id and publication status.
#[test]
fn t20p2_1_closure_evidence() {
    run_t20_closure_evidence("T20P2.1");
}

/// @verify=T20P2.2 — the declared closure output and supporting-document determination are recorded.
#[test]
fn t20p2_2_closure_evidence() {
    run_t20_closure_evidence("T20P2.2");
}

/// @verify=T20P3.1 — the Phase-G compliance review is recorded live against the live delivery contract.
#[test]
fn t20p3_1_closure_evidence() {
    run_t20_closure_evidence("T20P3.1");
}

/// @verify=T20P3.2 — the closure review is completed from the recorded evidence.
#[test]
fn t20p3_2_closure_evidence() {
    run_t20_closure_evidence("T20P3.2");
}
