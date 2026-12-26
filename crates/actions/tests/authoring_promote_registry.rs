//! Issue #3771 MEDIA-PROMOTE.9.2 — the promote action is in the registry EXPECTED set, a parity
//! sample, `docs/design/data/actions.json`, and the served OpenAPI lock.
//!
//! `cargo test -p conveyor-actions --test integration authoring_promote_registry -- --test-threads=1`

use conveyor_actions::ActionKind;
use conveyor_actions::openapi::operation_json;
use conveyor_actions::registry;
use serde_json::Value;

/// @verify=MEDIA-PROMOTE.9.2
#[test]
fn promote_action_registry_parity_and_openapi_lockstep() {
    let spec = registry()
        .get("authoring.promote_source")
        .expect("authoring.promote_source is registered");
    assert!(
        matches!(spec.kind, ActionKind::Internal),
        "the promote action is internal: {:?}",
        spec.kind
    );
    assert_eq!(spec.scope_names(), vec!["organisation:write"]);
    assert!(
        spec.timeout_ms >= 90_000,
        "promote declares an ingest-sized bound: {}",
        spec.timeout_ms
    );
    let op = operation_json(spec);
    assert_eq!(
        op["x-action-spec-hash"],
        spec.spec_hash(),
        "the operation carries the spec hash"
    );

    // Registry EXPECTED set + count mirror.
    let registry_src = include_str!("registry.rs");
    assert!(
        registry_src.contains("\"authoring.promote_source\""),
        "EXPECTED carries authoring.promote_source"
    );
    assert!(
        registry_src.contains("const EXPECTED: [&str; 1540]"),
        "EXPECTED count is 1540"
    );

    // Parity sample.
    let parity_src = include_str!("parity_http_mcp.rs");
    assert!(
        parity_src.contains("plain(\"authoring.promote_source\""),
        "parity_http_mcp.rs carries a promote sample"
    );

    // The committed action dump matches the live registry.
    let dump: Value = serde_json::from_str(include_str!("../../../docs/design/data/actions.json"))
        .expect("actions.json is JSON");
    let names: Vec<String> = dump["actions"]
        .as_array()
        .expect("actions array")
        .iter()
        .map(|value| value.as_str().expect("string action").to_owned())
        .collect();
    assert!(
        names.iter().any(|name| name == "authoring.promote_source"),
        "actions.json names authoring.promote_source"
    );
    let mut live: Vec<String> = registry().names().into_iter().map(str::to_owned).collect();
    live.sort_unstable();
    assert_eq!(
        names, live,
        "docs/design/data/actions.json matches the registry"
    );

    // The served OpenAPI document carries the action route and the REST promote route, and the
    // committed lock matches it exactly (`--print-openapi --check-lock`).
    let document = conveyor_api::openapi();
    let lock_path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../served-spec.lock.json");
    let lock = conveyor_actions::lock::check(&document, &lock_path)
        .expect("served-spec.lock.json must match the served document");
    for (method, path) in [
        ("POST", "/api/actions/authoring.promote_source/invocations"),
        (
            "POST",
            "/api/authoring/intakes/{id}/sources/{artifact}/promote",
        ),
    ] {
        let key = format!("{method} {path}");
        assert!(
            lock.operations.contains_key(&key),
            "served-spec.lock.json names {key}"
        );
        assert!(
            document["paths"]
                .get(path)
                .and_then(|item| item.get(method.to_ascii_lowercase()))
                .is_some(),
            "the served OpenAPI document carries {key}"
        );
    }
}
