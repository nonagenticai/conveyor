//! Gap-unit key binding tests (#3491, wave2-closures P1 — #3134 T10).
//!
//! These dedicated tests bind every originally unbound T10 scenario key (`T10P1.1`–`T10P2.5`)
//! to the executed offline T10 live-governance verifier:
//! `scripts/ci/tests/t10_live_governance.sh <KEY>` with `T10_REQUIRE_LIVE=1`. That verifier
//! asserts the live-record outcome from the read-backs under `docs/evidence/t10/live/` for the
//! scenario (plus its plan and gate bindings); the original HTTP+Postgres proof is
//! `crates/actions/tests/t10_live_governance.rs`. No successor test was edited.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn verify_live_governance(key: &str) {
    let output = Command::new("bash")
        .arg("scripts/ci/tests/t10_live_governance.sh")
        .arg(key)
        .current_dir(repo_root())
        .env("T10_REQUIRE_LIVE", "1")
        .output()
        .unwrap_or_else(|error| panic!("run t10_live_governance.sh {key}: {error}"));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "t10_live_governance.sh {key} exited {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status.code(),
    );
    let ok_line = format!("ok: {key}");
    let ok_prefix = format!("{ok_line} ");
    assert!(
        stdout
            .lines()
            .any(|line| line == ok_line || line.starts_with(&ok_prefix)),
        "t10_live_governance.sh {key} stdout has no `{ok_line}` line:\n{stdout}",
    );
}

/// @verify=T10P1.1 — PI cadences are approved, timeboxed and materialised on the live record.
#[test]
fn t10p1_1_pi_cadences_are_approved_timeboxed_and_materialised() {
    verify_live_governance("T10P1.1");
}

/// @verify=T10P1.2 — the ten SAFe concepts are typed, linked rows on the live snapshot.
#[test]
fn t10p1_2_safe_artefacts_are_typed_linked_rows() {
    verify_live_governance("T10P1.2");
}

/// @verify=T10P1.3 — demo credits reconcile the snapshot with the single approval record.
#[test]
fn t10p1_3_demo_credits_share_the_approval_record() {
    verify_live_governance("T10P1.3");
}

/// @verify=T10P1.4 — retros close and every lesson belongs to a closed retro.
#[test]
fn t10p1_4_retros_close_and_lessons_belong_to_closed_retros() {
    verify_live_governance("T10P1.4");
}

/// @verify=T10P1.5 — refinement cadences materialise through the one shared implementation.
#[test]
fn t10p1_5_cadences_refine_shares_one_implementation() {
    verify_live_governance("T10P1.5");
}

/// @verify=T10P2.1 — tranche reviews carry evidence, a pinned snapshot and a published document.
#[test]
fn t10p2_1_tranche_reviews_carry_evidence_and_document() {
    verify_live_governance("T10P2.1");
}

/// @verify=T10P2.2 — benefit profiles are six-group complete, register-linked and approval-gated.
#[test]
fn t10p2_2_benefit_profiles_are_six_group_gated_and_register_linked() {
    verify_live_governance("T10P2.2");
}

/// @verify=T10P2.3 — transition baselines are measured and the realization plan names its owner.
#[test]
fn t10p2_3_transition_baselines_are_measured_and_plan_names_owner() {
    verify_live_governance("T10P2.3");
}

/// @verify=T10P2.4 — benefit status agrees with realisation across snapshot and metrics.
#[test]
fn t10p2_4_benefit_status_agrees_with_realisation() {
    verify_live_governance("T10P2.4");
}

/// @verify=T10P2.5 — the never-refused gate flag has a governance consumer.
#[test]
fn t10p2_5_never_refused_gate_flag_has_a_governance_consumer() {
    verify_live_governance("T10P2.5");
}
