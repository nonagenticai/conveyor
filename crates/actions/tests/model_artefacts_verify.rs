//! conveyor#1461 — the model-artefacts verifier's three new proofs.
//!
//! The verifier is the Python operator tool (`scripts/model-artefacts.py --verify`); its
//! offline fixtures (`--self-test`) are the only way to prove the refusals without a live
//! record. This test runs the self-test at the repository root and asserts the three refusal
//! fixtures this unit adds: RV.1 (a stale authored source), RV.2 (a reordered step) and RV.3
//! (a manifest process_flow citation that names the wrong process).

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
