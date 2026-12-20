//! Data governance rows and the coverage read model (conveyor#2782): ownership,
//! classification and retention set/list roundtrips, the closed vocabularies, the refusal of a
//! retention policy with no enforcing path, and the coverage read model naming an ungoverned
//! table.
//!
//! `cargo test -p conveyor-actions --test data_governance`.

#[path = "support/mod.rs"]
mod support;

use conveyor_store::data_governance::{CoverageSubject, MissingGovernance, compute_coverage};
use serde_json::{Value, json};

const EMBEDDED_CATALOGUE: &str =
    include_str!("../../../docs/design/architecture/data-entities.json");

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn embedded_entity_count() -> u64 {
    let catalogue: Value =
        serde_json::from_str(EMBEDDED_CATALOGUE).expect("embedded catalogue is valid JSON");
    catalogue["entities"]
        .as_array()
        .expect("entities array")
        .len() as u64
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn governance_rows_roundtrip_and_coverage_names_an_ungoverned_table() {
    // DATA-GOV.1 (pure coverage read model): a governed table is counted; a table missing
    // governance is named with every missing field.
    let subjects = vec![
        CoverageSubject {
            table: "governed_fixture".to_owned(),
            context: "spine".to_owned(),
            owner: "fixture-owner".to_owned(),
            classification: "internal".to_owned(),
            retention_class: "operational".to_owned(),
        },
        CoverageSubject {
            table: "ungoverned_fixture".to_owned(),
            context: "orphan".to_owned(),
            owner: String::new(),
            classification: String::new(),
            retention_class: String::new(),
        },
    ];
    let summary = compute_coverage(&subjects, &[], &[], &[]);
    assert_eq!(summary.total, 2);
    assert_eq!(summary.governed, 1);
    assert_eq!(summary.owned, 1);
    assert_eq!(summary.classified, 1);
    assert_eq!(summary.retained, 1);
    assert_eq!(
        summary.missing,
        vec![MissingGovernance {
            table: "ungoverned_fixture".to_owned(),
            missing: vec![
                "owner".to_owned(),
                "classification".to_owned(),
                "retention_class".to_owned(),
            ],
        }]
    );

    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // The catalogue is fully governed at the head, and the list actions carry the coverage.
    let (status, body) = running
        .invoke(
            "data.ownership_list",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.ownership_list: {body}");
    let listed = output(&body);
    assert_eq!(listed["items"].as_array().expect("items").len(), 0);
    let total = embedded_entity_count();
    assert_eq!(listed["coverage"]["total"], total, "{listed}");
    assert_eq!(listed["coverage"]["governed"], total, "{listed}");
    assert_eq!(
        listed["coverage"]["missing"]
            .as_array()
            .expect("missing")
            .len(),
        0
    );

    // Ownership set/list roundtrip: set approved, filter, then upsert the same scope.
    let (status, body) = running
        .invoke(
            "data.ownership_set",
            "dev:alice",
            json!({
                "scope_kind": "table",
                "scope_name": "tenant",
                "owner": "platform-data-owner",
                "steward": "platform-data-steward",
                "approval_state": "approved",
                "approved_by": "owner",
                "approved_at": "2026-12-16T00:00:00Z",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.ownership_set: {body}");
    let row = output(&body);
    assert_eq!(row["scope_kind"], "table", "{row}");
    assert_eq!(row["scope_name"], "tenant", "{row}");
    assert_eq!(row["owner"], "platform-data-owner", "{row}");
    assert_eq!(row["steward"], "platform-data-steward", "{row}");
    assert_eq!(row["approval_state"], "approved", "{row}");
    assert!(row["id"].as_str().is_some_and(|id| !id.is_empty()), "{row}");

    let (status, body) = running
        .invoke(
            "data.ownership_set",
            "dev:alice",
            json!({
                "scope_kind": "table",
                "scope_name": "tenant",
                "owner": "platform-data-owner-2",
                "steward": "platform-data-steward",
                "approval_state": "approved",
                "approved_by": "owner",
                "approved_at": "2026-12-16T00:00:00Z",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.ownership_set upsert: {body}");
    let (status, body) = running
        .invoke(
            "data.ownership_list",
            "dev:alice",
            json!({"scope_kind": "table"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.ownership_list filter: {body}");
    let items = output(&body)["items"].as_array().expect("ownership items");
    assert_eq!(items.len(), 1, "upsert keeps one row per scope: {items:?}");
    assert_eq!(items[0]["owner"], "platform-data-owner-2", "{items:?}");

    // An unknown scope is refused by name.
    let (status, body) = running
        .invoke(
            "data.ownership_set",
            "dev:alice",
            json!({
                "scope_kind": "table",
                "scope_name": "no_such_table",
                "owner": "owner",
                "steward": "steward",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "unknown scope table is refused: {body}");
    assert!(body.to_string().contains("no_such_table"), "{body}");

    // An approved row without an approver/timestamp is refused.
    let (status, body) = running
        .invoke(
            "data.ownership_set",
            "dev:alice",
            json!({
                "scope_kind": "table",
                "scope_name": "tenant",
                "owner": "owner",
                "steward": "steward",
                "approval_state": "approved",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "approved without approver is refused: {body}");
    assert!(body.to_string().contains("approved_by"), "{body}");

    // Classification: closed vocabulary refusal and per table/column roundtrip.
    let (status, body) = running
        .invoke(
            "data.classification_set",
            "dev:alice",
            json!({
                "table": "app_user",
                "column": "email",
                "classification": "top-secret",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "unknown classification is refused: {body}");
    assert!(body.to_string().contains("top-secret"), "{body}");

    let (status, body) = running
        .invoke(
            "data.classification_set",
            "dev:alice",
            json!({
                "table": "app_user",
                "column": "email",
                "classification": "confidential",
                "personal_data": true,
                "approval_state": "approved",
                "approved_by": "owner",
                "approved_at": "2026-12-16T00:00:00Z",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.classification_set: {body}");
    let row = output(&body);
    assert_eq!(row["table"], "app_user", "{row}");
    assert_eq!(row["column"], "email", "{row}");
    assert_eq!(row["classification"], "confidential", "{row}");
    assert_eq!(row["personal_data"], true, "{row}");

    let (status, body) = running
        .invoke(
            "data.classification_set",
            "dev:alice",
            json!({
                "table": "secret",
                "classification": "restricted",
                "personal_data": false,
                "approval_state": "approved",
                "approved_by": "owner",
                "approved_at": "2026-12-16T00:00:00Z",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.classification_set table-level: {body}");
    assert_eq!(output(&body)["column"], Value::Null);

    let (status, body) = running
        .invoke(
            "data.classification_list",
            "dev:alice",
            json!({"table": "app_user"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.classification_list: {body}");
    let items = output(&body)["items"]
        .as_array()
        .expect("classification items");
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(items[0]["column"], "email", "{items:?}");
    assert_eq!(items[0]["classification"], "confidential", "{items:?}");

    // Retention: policy with no enforcing path refused naming the policy and enforcing_path,
    // then the valid policy roundtrips.
    let (status, body) = running
        .invoke(
            "data.retention_set",
            "dev:alice",
            json!({
                "policy": "retention.fixture-no-path",
                "subject_kind": "table",
                "subject_name": "event",
                "retention_class": "operational",
                "enforcing_path": "",
                "evidence": "apps/server/tests/prune.rs",
                "approval_state": "approved",
                "approved_by": "owner",
                "approved_at": "2026-12-16T00:00:00Z",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "missing enforcing_path is refused: {body}");
    assert!(
        body.to_string().contains("retention.fixture-no-path"),
        "the refusal names the policy: {body}"
    );
    assert!(
        body.to_string().contains("enforcing_path"),
        "the refusal names the missing enforcing_path: {body}"
    );

    let (status, body) = running
        .invoke(
            "data.retention_set",
            "dev:alice",
            json!({
                "policy": "retention.event-90d",
                "subject_kind": "table",
                "subject_name": "event",
                "retention_class": "operational",
                "enforcing_path": "crates/store/src/prune.rs",
                "evidence": "apps/server/tests/prune.rs",
                "approval_state": "approved",
                "approved_by": "owner",
                "approved_at": "2026-12-16T00:00:00Z",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.retention_set: {body}");
    let row = output(&body);
    assert_eq!(row["policy"], "retention.event-90d", "{row}");
    assert_eq!(row["retention_class"], "operational", "{row}");
    assert_eq!(row["enforcing_path"], "crates/store/src/prune.rs", "{row}");
    assert_eq!(row["evidence"], "apps/server/tests/prune.rs", "{row}");

    let (status, body) = running
        .invoke(
            "data.retention_list",
            "dev:alice",
            json!({"subject_kind": "table"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.retention_list: {body}");
    let items = output(&body)["items"].as_array().expect("retention items");
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(items[0]["policy"], "retention.event-90d", "{items:?}");
    assert_eq!(
        items[0]["enforcing_path"], "crates/store/src/prune.rs",
        "{items:?}"
    );

    running.shutdown().await;
}
