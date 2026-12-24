//! Gap-unit key binding tests (#3491, wave2-closures P2 — #3136 T6/T7/T14).
//!
//! Dedicated tests bind the original scenario keys to the executed offline verifier
//! `scripts/ci/tests/t6_t7_t14_live_proofs.sh`, which content-verifies the committed live
//! receipts and bindings for each scenario: the T14 scale receipts for OPSP1.1, the T7
//! pod-failure receipt for OPSP3.1, and the delivery units/exemption for OPSP4.1 and OPSP4.2.
//! No successor test was edited; each key lives here under its own `#[test]`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn assert_offline_proof(key: &str) {
    let root = repo_root();
    let output = Command::new("bash")
        .arg("scripts/ci/tests/t6_t7_t14_live_proofs.sh")
        .arg(key)
        .current_dir(&root)
        .output()
        .unwrap_or_else(|error| {
            panic!(
                "failed to run t6_t7_t14_live_proofs.sh for {key} in {}: {error}",
                root.display()
            )
        });
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "t6_t7_t14_live_proofs.sh {key} failed (exit {:?})\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status.code()
    );
    assert!(
        stdout.contains(&format!("ok: {key}")),
        "t6_t7_t14_live_proofs.sh {key} did not report `ok: {key}`\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
}

/// @verify=OPSP1.1 — T14 scale-down/up/restore receipts record deployment, replicas
/// before/after and command, content-verified offline.
#[test]
fn opsp1_1_t14_scale_receipts_are_content_verified() {
    assert_offline_proof("OPSP1.1");
}

/// @verify=OPSP3.1 — T7 pod-failure live-proof receipt is content-verified and hollow or
/// label-only receipts are refused.
#[test]
fn opsp3_1_t7_pod_failure_live_proof_receipt_is_content_verified() {
    assert_offline_proof("OPSP3.1");
}

/// @verify=OPSP4.1 — programme deliveries are development_projects rows or covered by the
/// recorded exemption, with no uncovered deliveries.
#[test]
fn opsp4_1_programme_deliveries_are_recorded_or_exempted() {
    assert_offline_proof("OPSP4.1");
}

/// @verify=OPSP4.2 — the exemption names class/list, reason and deciding approver, and an
/// uncovered delivery is reported.
#[test]
fn opsp4_2_exemption_names_class_reason_and_approver() {
    assert_offline_proof("OPSP4.2");
}
