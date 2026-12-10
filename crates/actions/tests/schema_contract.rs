//! The declared output schema describes the document the action returns (#2164).
//!
//! Two source defects let a 2xx body contradict its own declared output schema: the tenant
//! tier's `dependencies` list was skipped when empty although the schema marks it required, and
//! the media-discovery passthrough declared an object for a service that answers a JSON array.
//! These integration tests are the PR's `@verify` bindings for the two source-level assertions;
//! the live re-probe of the served deployment is separate and deployment-gated.
//!
//! `cargo test -p conveyor-actions --test schema_contract`.

use conveyor_actions::ops::stack::{DependenciesOut, DependencySummaryOut};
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
