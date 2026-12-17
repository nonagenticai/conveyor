//! The declared output schema describes the document the action returns (#2164).
//!
//! Two source defects let a 2xx body contradict its own declared output schema: the tenant
//! tier's `dependencies` list was skipped when empty although the schema marks it required, and
//! the media-discovery passthrough declared an object for a service that answers a JSON array.
//! These integration tests are the PR's `@verify` bindings for the source-level assertions; the
//! live four-row re-probe of the served deployment is separate and deployment-gated.
//!
//! `cargo test -p conveyor-actions --test schema_contract`.

use conveyor_actions::ops::stack::{DependenciesOut, DependencySummaryOut, StackPodsOut};
use conveyor_actions::registry;
use serde_json::json;

/// @verify=SCH.1 — the ops `dependencies` member is always present, even when the tenant tier's
/// list is empty. The output schema marks it required, so omitting it would return a 2xx body its
/// own contract calls impossible.
#[test]
fn an_empty_dependencies_list_is_always_serialised() {
    let out = DependenciesOut {
        tier: "tenant".to_owned(),
        checked_at: "2026-12-10T00:00:00+00:00".to_owned(),
        dependencies: Vec::new(),
        summary: Some(DependencySummaryOut {
            up: 0,
            down: 0,
            total: 0,
        }),
    };
    let body = serde_json::to_value(&out).expect("DependenciesOut serialises");
    assert_eq!(
        body.get("dependencies"),
        Some(&json!([])),
        "an empty list must still be present: the output schema requires it"
    );
}

/// @verify=PODS.1 — the tenant tier withholds the pod list, and the section still carries the
/// required `items` member as an empty list. The output schema marks `items` required, so
/// omitting it when empty would return a 2xx body its own contract calls impossible (the same
/// residual #2173 fixed for `dependencies`).
#[test]
fn pods_withheld_section_always_serialises_items() {
    let out = StackPodsOut {
        state: "withheld".to_owned(),
        namespace: None,
        count: None,
        reason: Some("no cluster credential in this process".to_owned()),
        items: Vec::new(),
    };
    let body = serde_json::to_value(&out).expect("StackPodsOut serialises");
    assert_eq!(body.get("state"), Some(&json!("withheld")));
    assert_eq!(
        body.get("items"),
        Some(&json!([])),
        "a withheld section must still carry items: the output schema requires it"
    );
}

/// @verify=PODS.2 — the platform tier's non-empty list is unchanged: `items` still serialises
/// as the returned pods.
#[test]
fn pods_platform_list_still_serialises_items() {
    let items = vec![json!({"metadata": {"name": "conveyor-1"}})];
    let out = StackPodsOut {
        state: "ok".to_owned(),
        namespace: Some("conveyor".to_owned()),
        count: Some(1),
        reason: None,
        items: items.clone(),
    };
    let body = serde_json::to_value(&out).expect("StackPodsOut serialises");
    assert_eq!(body.get("items"), Some(&json!(items)));
}

/// @verify=PODS.3 — the local precondition for the live re-probe: the declared `ops.stack`
/// output schema requires `pods.items`, so a deployment carrying this fix can only answer a
/// conforming 200 for the withheld tier. The live row itself is re-probed after deployment.
#[test]
fn the_ops_stack_schema_requires_pods_items() {
    let schema = registry()
        .get("ops.stack")
        .expect("ops.stack is registered")
        .output_schema();
    let pods = schema
        .pointer("/$defs/StackPodsOut")
        .or_else(|| schema.pointer("/properties/pods"))
        .expect("the ops.stack output schema defines its pods section");
    let required = pods
        .get("required")
        .and_then(|value| value.as_array())
        .expect("the pods section declares required members");
    assert!(
        required.iter().any(|member| member == "items"),
        "the pods section must require `items`, so the withheld 200 must carry it: {schema}"
    );
}

/// @verify=SCH.2 — a passthrough action accepts a list. `GET /api/search/sources` and
/// `GET /api/collections` answer a top-level array, so the declared output schema must carry no
/// `type` constraint (`{}`) and admit the document the service actually returns.
#[test]
fn the_passthrough_schema_admits_a_list() {
    let spec = registry()
        .get("media_discovery.collections")
        .expect("media_discovery.collections is registered");
    assert_eq!(
        spec.output_schema(),
        json!({}),
        "an empty schema admits the array the media service returns; `type: object` does not"
    );
}

/// @verify=SCH.3 — no declared output schema contradicts the document the action returns. The
/// live four-row read sweep is deployment-gated; this asserts its invariant against the same
/// registry the served document is built from: both ops reads declare `dependencies` required
/// (so the tenant tier's empty list must still be serialised — SCH.1) and both media
/// passthroughs declare a schema that admits a top-level array (SCH.2).
#[test]
fn no_declared_schema_contradicts_the_document_it_returns() {
    let registry = registry();
    for name in ["ops.dependency_health", "ops.stack"] {
        let schema = registry
            .get(name)
            .unwrap_or_else(|| panic!("{name} is registered"))
            .output_schema();
        let required = schema["required"]
            .as_array()
            .unwrap_or_else(|| panic!("{name}'s output schema is an object: {schema}"));
        assert!(
            required.iter().any(|member| member == "dependencies"),
            "{name} declares `dependencies` required, so the document must always carry it: {schema}"
        );
    }
    for name in ["media_discovery.collections", "media_discovery.sources"] {
        assert_eq!(
            registry
                .get(name)
                .unwrap_or_else(|| panic!("{name} is registered"))
                .output_schema(),
            json!({}),
            "{name} must admit the array the service returns"
        );
    }
}

/// @verify=SCH.4 — the lock matches the served document. The lock is one sha256 per
/// `$ref`-resolved operation, written by `--print-openapi --write-lock`; this rebuilds the
/// served document from the same router and registry the binary folds, and runs the check
/// `--check-lock` runs. The four operations whose schemas moved must be present in the
/// regenerated lock.
#[test]
fn the_lock_matches_the_served_document() {
    let document = conveyor_api::openapi();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../served-spec.lock.json");
    let lock = conveyor_actions::lock::check(&document, &path).expect(
        "served-spec.lock.json must match the served document: run `--print-openapi --write-lock`",
    );
    for operation in [
        "POST /api/actions/ops.dependency_health/invocations",
        "POST /api/actions/ops.stack/invocations",
        "POST /api/actions/media_discovery.collections/invocations",
        "POST /api/actions/media_discovery.sources/invocations",
    ] {
        assert!(
            lock.operations.contains_key(operation),
            "the lock must carry the operation whose schema moved: {operation}"
        );
    }
}

/// @verify=CW-2.2 — the served document matches served-spec.lock.json and the lock carries the
/// nine coding_workspaces operations.
#[test]
fn the_lock_carries_the_coding_workspace_operations() {
    let document = conveyor_api::openapi();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../served-spec.lock.json");
    let lock = conveyor_actions::lock::check(&document, &path)
        .expect("served-spec.lock.json must match the served document");
    for action in [
        "create", "status", "tree", "read", "search", "apply", "import", "diff", "symbols", "list",
        "delete", "restore",
    ] {
        let operation = format!("POST /api/actions/coding_workspaces.{action}/invocations");
        assert!(
            lock.operations.contains_key(&operation),
            "{operation} missing from the lock"
        );
    }
    for action in ["cancel", "events"] {
        let operation = format!("POST /api/actions/coding_jobs.{action}/invocations");
        assert!(
            lock.operations.contains_key(&operation),
            "{operation} missing from the lock"
        );
    }
}
