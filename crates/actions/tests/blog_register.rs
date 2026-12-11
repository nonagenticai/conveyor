//! @verify=R05.3 / @verify=R05.4 / @verify=R11.2 / @verify=R11.4 — the blog programme's
//! architecture register carries the production seam, the register plus the plan corpus pass
//! their offline checks, the phase-3 fan-out model is complete, and the live studio served the
//! four new documents.
//!
//! These are record checks, not behaviour tests: `blog_seam.rs` proves the seam runs,
//! `blog_render.rs`/`blog_figures.rs`/`blog_ingestion.rs` prove each action. Here the subject is
//! the documented model the studio publishes.
//!
//! @verify=R05.3 names [`model_carries_the_render_and_dist_steps`].
//! @verify=R05.4 names [`register_and_plans_pass_their_offline_checks`].
//! @verify=R11.2 names [`model_and_studio_carry_the_fanout`].
//! @verify=R11.4 names [`studio_serves_the_new_documents`].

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

/// @verify=R11.2 — the phase-3 fan-out shape is in the extended model: every new service and
/// object in the application model, three real steps in the research-and-review BPMN, and the
/// offline `model-artefacts --check --project BLOG-PROGRAMME`.
#[test]
fn model_and_studio_carry_the_fanout() {
    let root = repo_root();
    let keys = application_keys(&root);

    // Every service and object the phase-3 fan-out introduces is in the application model.
    for key in [
        "svc-check",
        "svc-claim-map",
        "svc-review-certify",
        "svc-publish",
        "obj-claim",
        "obj-artefact",
        "obj-question",
        "obj-coverage",
        "obj-review",
        "obj-process",
        "obj-workflow",
        "obj-agent",
    ] {
        assert!(
            keys.iter().any(|candidate| candidate == key),
            "the application model carries {key}"
        );
    }

    // The research-and-review process carries the fan-out steps as written in the BPMN.
    let process = std::fs::read_to_string(
        root.join("docs/architecture/blog-programme/processes/blog-research-review-fanout.bpmn"),
    )
    .expect("the research and review fan-out process");
    for step in [
        "Partition the brief into at most eight research items",
        "Flatten the collected researcher outputs",
        "Converge N verdicts to pass or fail",
        "Prepare publish; write article evidence only after a pass",
    ] {
        assert!(process.contains(step), "the process names the step: {step}");
    }

    let output = Command::new("python3")
        .args([
            "scripts/model-artefacts.py",
            "--check",
            "--project",
            "BLOG-PROGRAMME",
        ])
        .current_dir(&root)
        .output()
        .expect("run model-artefacts --check");
    assert!(
        output.status.success(),
        "model-artefacts --check exited {:?}: {}{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

/// @verify=R11.4 — the recorded live capture proves the studio served the four new documents,
/// each with an HTTP 200 and a non-empty body. No network call: the subject is the evidence.
#[test]
fn studio_serves_the_new_documents() {
    let root = repo_root();
    let path = root.join("docs/evidence/asset-authoring/blog-programme/live-studio.json");
    let text = std::fs::read_to_string(&path).expect("the live studio evidence");
    let document: serde_json::Value = serde_json::from_str(&text).expect("the evidence is JSON");

    let captured_at = document["captured_at"].as_str().unwrap_or_default();
    assert!(!captured_at.is_empty(), "the capture records captured_at");

    let expected = [
        (
            "01a26144-3c22-71ea-90fb-9a58fa3f5562",
            "Application communication",
        ),
        ("01a26144-6af8-7687-b716-45bc52e91f54", "Logical data"),
        ("01a26147-e63d-717f-a801-c82d5de2f150", "Publish and verify"),
        (
            "01a26149-88b0-751c-99b9-81db35c863b3",
            "Research and review fan-out",
        ),
    ];

    let documents = document["documents"]
        .as_array()
        .expect("the capture has documents");
    assert_eq!(documents.len(), 4, "four documents captured");
    for (entry, (id, title)) in documents.iter().zip(expected) {
        assert_eq!(entry["id"].as_str(), Some(id), "the entry carries its id");
        let url = entry["url"].as_str().unwrap_or_default();
        assert!(url.contains(id), "the url names the document: {url}");
        assert_eq!(entry["http"].as_u64(), Some(200), "{id} served HTTP 200");
        let bytes = entry["bytes"].as_u64().unwrap_or(0);
        assert!(bytes > 0, "{id} served a non-empty body");
        let recorded = entry["title"].as_str().unwrap_or_default();
        assert!(
            recorded.contains(title),
            "{id} title carries {title}: {recorded}"
        );
        // The captured body is committed beside the capture, so the recorded sha256 is checkable
        // rather than an assertion: the bytes the studio served are the bytes the capture names.
        let body = std::fs::read(
            root.join("docs/evidence/asset-authoring/blog-programme/live-studio")
                .join(format!("{id}.html")),
        )
        .unwrap_or_else(|error| panic!("the captured body for {id}: {error}"));
        assert_eq!(
            body.len() as u64,
            bytes,
            "{id} body length matches the capture"
        );
        let digest = sha256_hex(&body);
        assert_eq!(
            entry["sha256"].as_str(),
            Some(digest.as_str()),
            "{id} body sha256 matches the capture"
        );
    }
}

/// The hex SHA-256 of a byte slice.
fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    // The digest is a GenericArray whose LowerHex is not implemented for this version, so the
    // bytes are hex-encoded here rather than through `format!("{:x}", …)`.
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    hex
}
