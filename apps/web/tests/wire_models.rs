//! Host-side check that the web console's wire models match the server view structs.
//!
//! `scripts/check-web-wire-models.py` compares every `Deserialize` struct in `apps/web/src`
//! (`models.rs` and the per-screen wire structs) with the server structs under `crates/`, and
//! fails on a renamed or removed field or an incompatible type. Running it from this host
//! test list keeps the check in the PR's `checks` shard for any `apps/web` change without a
//! `.github/` global-closure edit.

use std::path::PathBuf;
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|path| path.parent())
        .expect("apps/web is two levels below the repository root")
        .to_path_buf()
}

fn run_script(args: &[&str]) -> std::process::Output {
    Command::new("python3")
        .arg("scripts/check-web-wire-models.py")
        .args(args)
        .current_dir(repo_root())
        .output()
        .expect("python3 runs scripts/check-web-wire-models.py")
}

#[test]
fn web_wire_models_match_the_server_view_structs() {
    let output = run_script(&["--repo", ".", "--quiet"]);
    assert!(
        output.status.success(),
        "web wire drift:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn web_wire_models_check_self_test_proves_drift_detection() {
    let output = run_script(&["--self-test"]);
    assert!(
        output.status.success(),
        "wire-model self-test failed:\n{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
