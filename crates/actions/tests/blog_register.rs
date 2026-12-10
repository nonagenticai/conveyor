//! @verify=R05.3 / @verify=R05.4 — the blog programme's architecture register carries the
//! production seam, and the register plus the plan corpus pass their offline checks.
//!
//! These are record checks, not behaviour tests: `blog_seam.rs` proves the seam runs,
//! `blog_render.rs`/`blog_figures.rs`/`blog_ingestion.rs` prove each action. Here the subject is
//! the documented model the studio publishes.
//!
//! @verify=R05.3 names [`model_carries_the_render_and_dist_steps`].
//! @verify=R05.4 names [`register_and_plans_pass_their_offline_checks`].

use std::path::{Path, PathBuf};
use std::process::Command;

/// The repository root, from this crate's manifest directory.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the repository root")
}

/// Every element key in the programme's application model.
fn application_keys(root: &Path) -> Vec<String> {
    let path = root.join("docs/architecture/blog-programme/models/c_hld.archimate.json");
    let text = std::fs::read_to_string(&path).expect("the application model");
    let document: serde_json::Value = serde_json::from_str(&text).expect("the model is JSON");
    document["elements"]
        .as_array()
        .expect("the model has elements")
        .iter()
        .filter_map(|element| element["key"].as_str().map(str::to_owned))
        .collect()
}

/// @verify=R05.3
/// @verify=R11.2 — offline half only: the extended ArchiMate/UML/BPMN model carries the new fan-out shape and passes
/// the offline `model-artefacts --check --project BLOG-PROGRAMME`; the live studio publish of the
/// new documents is a recorded post-merge step, not this offline check.
#[test]
fn model_carries_the_render_and_dist_steps() {
    let root = repo_root();
    let keys = application_keys(&root);

    // Every service and data object the phase-2 seam introduced is in the register.
    for key in [
        "svc-render",
        "svc-figure",
        "svc-ingest",
        "svc-slices",
        "obj-article",
        "obj-figure-plan",
    ] {
        assert!(
            keys.iter().any(|candidate| candidate == key),
            "the application model carries {key}"
        );
    }

    // The publish-and-verify process names the render, the dist rebuild, the merge and the
    // verification pinned to the merge sha.
    let process = std::fs::read_to_string(
        root.join("docs/architecture/blog-programme/processes/blog-publish-verify.bpmn"),
    )
    .expect("the publish-and-verify process");
    for step in [
        "Render the article document",
        "Homepage dist rebuild",
        "Merge the one PR",
        "Verify pinned to the merge SHA",
    ] {
        assert!(process.contains(step), "the process names the step: {step}");
    }
}

/// @verify=R05.4
/// @verify=R11.4 — offline half only: the offline register and plan checks pass; serving the new documents from the
/// live studio is a recorded post-merge step, not this offline check.
#[test]
fn register_and_plans_pass_their_offline_checks() {
    let root = repo_root();
    for (script, arguments) in [
        ("scripts/ci/check-blog-plans.py", vec!["--verify-ids"]),
        (
            "scripts/model-artefacts.py",
            vec!["--check", "--project", "BLOG-PROGRAMME"],
        ),
    ] {
        let output = Command::new("python3")
            .arg(script)
            .args(&arguments)
            .current_dir(&root)
            .output()
            .unwrap_or_else(|error| panic!("run {script}: {error}"));
        assert!(
            output.status.success(),
            "{script} {} exited {:?}: {}{}",
            arguments.join(" "),
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }
}
