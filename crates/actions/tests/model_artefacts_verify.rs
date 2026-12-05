//! conveyor#1461 — the model-artefacts verifier's three new proofs.
//!
//! The verifier is the Python operator tool (`scripts/model-artefacts.py --verify`); its
//! offline fixtures (`--self-test`) are the only way to prove the refusals without a live
//! record. This test runs the self-test at the repository root and asserts the three refusal
//! fixtures this unit adds: RV.1 (a stale authored source), RV.2 (a reordered step) and RV.3
//! (a manifest process_flow citation that names the wrong process).
//!
//! conveyor#1597 adds the entries-count and drift fixtures; the tests below carry its four
//! `@verify` ids.

use std::path::PathBuf;
use std::process::Command;

fn self_test() -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = Command::new("python3")
        .args(["-I", "scripts/model-artefacts.py", "--self-test"])
        .current_dir(&root)
        .output()
        .expect("run the model-artefacts self-test");
    assert!(
        output.status.success(),
        "self-test failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn a_stale_source_fails_verify() {
    let stdout = self_test();
    assert!(
        stdout.contains("RV.1 a stale source fails verify"),
        "the self-test did not exercise the stale-source fixture:\n{stdout}"
    );
}

#[test]
fn a_reordered_step_fails_verify() {
    let stdout = self_test();
    assert!(
        stdout.contains("RV.2 a reordered step fails verify"),
        "the self-test did not exercise the reordered-step fixture:\n{stdout}"
    );
}

#[test]
fn a_mis_cited_process_artefact_is_caught() {
    let stdout = self_test();
    assert!(
        stdout.contains("RV.3 a mis-cited process artefact is caught"),
        "the self-test did not exercise the mis-cited citation fixture:\n{stdout}"
    );
}

// conveyor#1597 — the entries-count and drift proofs. The self-test carries the fixtures; these
// tests carry the issue's four `@verify` ids so each id names a real test in the delivered tree.
// The live P0/GEMBA-WALK run stays the read-only operator path recorded in the PR's DoD.

#[test]
fn entries_count_pass() {
    let stdout = self_test();
    assert!(
        stdout.contains("entries-count-pass the exact entry count passes verify"),
        "the self-test did not exercise the exact-count fixture:\n{stdout}"
    );
}

#[test]
fn entries_count_short() {
    let stdout = self_test();
    assert!(
        stdout.contains("entries-count-short one missing entry fails verify"),
        "the self-test did not exercise the short-count fixture:\n{stdout}"
    );
}

#[test]
fn entries_current_drift() {
    let stdout = self_test();
    assert!(
        stdout.contains("entries-current-drift a short row is re-authored"),
        "the self-test did not exercise the drifted-current fixture:\n{stdout}"
    );
}

#[test]
fn entries_live_no_false_positive() {
    // Offline stand-in for the live rows: the self-test's complete and restored fixtures must
    // pass, so the stronger check raises no false positive on a well-formed row.
    let stdout = self_test();
    assert!(
        !stdout.contains("FAIL:"),
        "entries-live-no-false-positive saw a false positive on a well-formed row:\n{stdout}"
    );
}
