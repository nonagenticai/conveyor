//! Gap-unit key binding tests for the media area (#3411): the proof-path scenario of closed
//! unit #2744 (`media.prepare_image` on every registry mirror).
//!
//! Every scenario carries a literal `@verify=<KEY>` tag on its own dedicated test; no existing
//! successor test was edited (strict owner ruling 2026-12-22).

use std::path::{Path, PathBuf};
use std::process::Command;

use conveyor_actions::registry::registry;
use conveyor_actions::{ActionKind, Effect};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the worktree root resolves")
}

/// @verify=IMG-PREP.3.1 — `media.prepare_image` is registered as an internal write action, the
/// offline registry-invariants check passes, and every registry mirror names it.
#[test]
fn prepare_image_is_registered_and_named_by_every_registry_mirror() {
    let root = repo_root();

    // 1. The compiled registry carries media.prepare_image as an internal write action.
    let spec = registry()
        .get("media.prepare_image")
        .expect("media.prepare_image is in the compiled registry");
    assert_eq!(
        spec.kind,
        ActionKind::Internal,
        "media.prepare_image is an internal action"
    );
    assert_eq!(
        spec.effect,
        Effect::Write,
        "media.prepare_image is a write action"
    );
    assert!(
        spec.scopes
            .iter()
            .any(|scope| scope.as_str() == "capabilities:write"),
        "media.prepare_image declares capabilities:write: {:?}",
        spec.scopes
    );

    // 2. The registry invariants check passes over this working tree.
    let script = root.join("scripts/check-registry-invariants.py");
    let output = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .args([
            "--root",
            root.to_str().expect("utf-8 worktree root"),
            "--check",
        ])
        .current_dir(&root)
        .output()
        .unwrap_or_else(|error| panic!("run {script:?}: {error}"));
    assert!(
        output.status.success(),
        "check-registry-invariants.py --check exited {:?}: {}{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );

    // 3. Every mirror that names actions names media.prepare_image.
    for mirror in [
        "crates/actions/tests/registry.rs",
        "crates/actions/tests/parity_http_mcp.rs",
        "docs/design/data/actions.json",
    ] {
        let content = std::fs::read_to_string(root.join(mirror))
            .unwrap_or_else(|error| panic!("read {mirror}: {error}"));
        assert!(
            content.contains("\"media.prepare_image\""),
            "{mirror} does not name media.prepare_image"
        );
    }
    // The API count mirror is a count rather than a name list; the script above proved it
    // equals the compiled registry length including media.prepare_image.
    let api = std::fs::read_to_string(root.join("crates/api/src/lib.rs"))
        .expect("read crates/api/src/lib.rs");
    assert!(
        api.contains("registry.len()"),
        "the API mirror asserts the registry count"
    );
}
