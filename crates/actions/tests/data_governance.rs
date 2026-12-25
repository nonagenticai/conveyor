//! Data governance rows and the coverage read model (conveyor#2782): ownership,
//! classification and retention set/list roundtrips, the closed vocabularies, the refusal of a
//! retention policy with no enforcing path, and the coverage read model naming an ungoverned
//! table.
//!
//! `cargo test -p conveyor-actions --test data_governance`.

use crate::support;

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

/// `data.crosswalk_set` (C2 H2-D2 write): creates a pending pinned reference, upserts
/// idempotently on `(tenant, entity, record_id, system)`, updates in place, and records a human
/// approval plus deterministic merge; a second tenant's crosswalk stays isolated.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crosswalk_set_upserts_pinned_references_and_human_approves_a_merge() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let create = json!({
        "entity": "document",
        "record_id": "doc-a",
        "system": "strata",
        "external_id": "pack:doc:a@1",
        "source": "document.content_hash",
        "match_rule": "content_hash",
    });
    let (status, body) = running
        .invoke(
            "data.crosswalk_set",
            "dev:alice",
            create.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.crosswalk_set create: {body}");
    let row = output(&body);
    assert_eq!(row["entity"], "document", "{row}");
    assert_eq!(row["record_id"], "doc-a", "{row}");
    assert_eq!(row["system"], "strata", "{row}");
    assert_eq!(row["external_id"], "pack:doc:a@1", "{row}");
    assert_eq!(row["approval_state"], "pending", "{row}");
    assert!(row["approved_by"].is_null(), "{row}");
    assert!(row["approved_at"].is_null(), "{row}");
    assert!(row["merged_into"].is_null(), "{row}");

    // Idempotent upsert on (tenant, entity, record_id, system): re-running the same input
    // leaves one entry with the same values.
    let (status, body) = running
        .invoke("data.crosswalk_set", "dev:alice", create, None, None, None)
        .await;
    assert_eq!(status, 200, "data.crosswalk_set idempotent: {body}");
    assert_eq!(output(&body)["external_id"], "pack:doc:a@1");
    let (status, body) = running
        .invoke(
            "data.crosswalk_get",
            "dev:alice",
            json!({"entity": "document"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.crosswalk_get: {body}");
    let entries = output(&body)["entries"].as_array().expect("entries");
    assert_eq!(
        entries.len(),
        1,
        "the upsert keeps one entry per (entity, record, system): {entries:?}"
    );
    assert_eq!(entries[0]["approval_state"], "pending", "{entries:?}");

    // Update the pinned reference in place (same key).
    let (status, body) = running
        .invoke(
            "data.crosswalk_set",
            "dev:alice",
            json!({
                "entity": "document",
                "record_id": "doc-a",
                "system": "strata",
                "external_id": "pack:doc:a@2",
                "source": "document.external_ref",
                "match_rule": "pinned_reference",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.crosswalk_set update: {body}");
    assert_eq!(output(&body)["external_id"], "pack:doc:a@2");
    assert_eq!(output(&body)["match_rule"], "pinned_reference");

    // Human approval and a deterministic merge of the same entry.
    let (status, body) = running
        .invoke(
            "data.crosswalk_set",
            "dev:alice",
            json!({
                "entity": "document",
                "record_id": "doc-a",
                "system": "strata",
                "external_id": "pack:doc:a@2",
                "source": "document.external_ref",
                "match_rule": "pinned_reference",
                "approval_state": "approved",
                "approved_by": "alice",
                "approved_at": "2026-12-23T00:00:00Z",
                "merged_into": "doc-root",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.crosswalk_set approve+merge: {body}");
    let row = output(&body);
    assert_eq!(row["approval_state"], "approved", "{row}");
    assert_eq!(row["approved_by"], "alice", "{row}");
    assert!(row["approved_at"].is_string(), "{row}");
    assert_eq!(row["merged_into"], "doc-root", "{row}");

    // Tenant isolation: dev-b sees none of dev-a's crosswalk, and its own write is separate.
    let _bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let (status, body) = running
        .invoke(
            "data.crosswalk_get",
            "dev:bob",
            json!({"entity": "document"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "dev:bob crosswalk_get: {body}");
    assert_eq!(
        output(&body)["entries"].as_array().expect("entries").len(),
        0,
        "{body}"
    );
    let (status, body) = running
        .invoke(
            "data.crosswalk_set",
            "dev:bob",
            json!({
                "entity": "document",
                "record_id": "doc-a",
                "system": "strata",
                "external_id": "pack:doc:b@1",
                "source": "document.external_ref",
                "match_rule": "pinned_reference",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "dev:bob crosswalk_set: {body}");
    let (status, body) = running
        .invoke(
            "data.crosswalk_get",
            "dev:bob",
            json!({"entity": "document"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "dev:bob crosswalk_get after write: {body}");
    let bob_entries = output(&body)["entries"].as_array().expect("entries");
    assert_eq!(bob_entries.len(), 1, "{bob_entries:?}");
    assert_eq!(
        bob_entries[0]["external_id"], "pack:doc:b@1",
        "{bob_entries:?}"
    );
    let (status, body) = running
        .invoke(
            "data.crosswalk_get",
            "dev:alice",
            json!({"entity": "document", "system": "strata"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 200,
        "dev:alice crosswalk_get after bob write: {body}"
    );
    let alice_entries = output(&body)["entries"].as_array().expect("entries");
    assert_eq!(alice_entries.len(), 1, "{alice_entries:?}");
    assert_eq!(
        alice_entries[0]["external_id"], "pack:doc:a@2",
        "{alice_entries:?}"
    );
    assert_eq!(
        alice_entries[0]["approval_state"], "approved",
        "{alice_entries:?}"
    );

    running.shutdown().await;
}

/// `data.crosswalk_set` refusals: a copied payload, unknown entity/system/match-rule, a create
/// that self-approves or carries approval fields, an approval without an approver, a merge
/// without approval or into itself, and a machine principal trying to approve.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crosswalk_set_refuses_copied_payload_unknown_vocabulary_and_self_approval() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // Seed one pending proposal to update against.
    let (status, body) = running
        .invoke(
            "data.crosswalk_set",
            "dev:alice",
            json!({
                "entity": "document",
                "record_id": "doc-a",
                "system": "github",
                "external_id": "nonagenticai/conveyor#2784",
                "source": "development_project.issue_ref",
                "match_rule": "repo_issue_ref",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "seed crosswalk proposal: {body}");

    // Copied payload: the closed input schema refuses an undeclared member 422 unknown_field.
    let (status, body) = running
        .invoke(
            "data.crosswalk_set",
            "dev:alice",
            json!({
                "entity": "document",
                "record_id": "doc-a",
                "system": "github",
                "external_id": "nonagenticai/conveyor#2784",
                "source": "development_project.issue_ref",
                "match_rule": "repo_issue_ref",
                "payload": {"id": "copied external row"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "copied payload is refused: {body}");
    assert!(body.to_string().contains("unknown_field"), "{body}");
    assert!(body.to_string().contains("payload"), "{body}");

    // Unknown entity, unknown system and a match rule not declared for the system are named.
    for (case, needle) in [
        (
            json!({
                "entity": "no_such_entity", "record_id": "r", "system": "strata",
                "external_id": "x", "source": "s", "match_rule": "content_hash",
            }),
            "no_such_entity",
        ),
        (
            json!({
                "entity": "document", "record_id": "r", "system": "salesforce",
                "external_id": "x", "source": "s", "match_rule": "content_hash",
            }),
            "salesforce",
        ),
        (
            json!({
                "entity": "document", "record_id": "r", "system": "strata",
                "external_id": "x", "source": "s", "match_rule": "namespace_job_name",
            }),
            "namespace_job_name",
        ),
    ] {
        let (status, body) = running
            .invoke("data.crosswalk_set", "dev:alice", case, None, None, None)
            .await;
        assert_eq!(status, 422, "refusal naming {needle}: {body}");
        assert!(
            body.to_string().contains(needle),
            "the refusal names {needle}: {body}"
        );
    }

    // A create is pending only: it cannot self-approve, carry approval fields, or merge.
    let (status, body) = running
        .invoke(
            "data.crosswalk_set",
            "dev:alice",
            json!({
                "entity": "document", "record_id": "doc-new", "system": "strata",
                "external_id": "pack:new@1", "source": "document.external_ref",
                "match_rule": "pinned_reference",
                "approval_state": "approved", "approved_by": "alice",
                "approved_at": "2026-12-23T00:00:00Z",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "a create cannot self-approve: {body}");
    assert!(body.to_string().contains("pending"), "{body}");
    let (status, body) = running
        .invoke(
            "data.crosswalk_set",
            "dev:alice",
            json!({
                "entity": "document", "record_id": "doc-new", "system": "strata",
                "external_id": "pack:new@1", "source": "document.external_ref",
                "match_rule": "pinned_reference", "approved_by": "alice",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "a create cannot set approved_by: {body}");
    assert!(body.to_string().contains("approved_by"), "{body}");
    let (status, body) = running
        .invoke(
            "data.crosswalk_set",
            "dev:alice",
            json!({
                "entity": "document", "record_id": "doc-new", "system": "strata",
                "external_id": "pack:new@1", "source": "document.external_ref",
                "match_rule": "pinned_reference", "merged_into": "doc-root",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "a create cannot merge: {body}");
    assert!(body.to_string().contains("merged_into"), "{body}");

    // Approval needs an approver and timestamp; a merge needs an approval; an entry cannot
    // merge into itself; a pending row cannot carry approved_by.
    let (status, body) = running
        .invoke(
            "data.crosswalk_set",
            "dev:alice",
            json!({
                "entity": "document", "record_id": "doc-a", "system": "github",
                "external_id": "nonagenticai/conveyor#2784",
                "source": "development_project.issue_ref",
                "match_rule": "repo_issue_ref", "approval_state": "approved",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 422,
        "approved without an approver is refused: {body}"
    );
    assert!(body.to_string().contains("approved_by"), "{body}");
    let (status, body) = running
        .invoke(
            "data.crosswalk_set",
            "dev:alice",
            json!({
                "entity": "document", "record_id": "doc-a", "system": "github",
                "external_id": "nonagenticai/conveyor#2784",
                "source": "development_project.issue_ref",
                "match_rule": "repo_issue_ref", "approved_by": "alice",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "pending with approved_by is refused: {body}");
    let (status, body) = running
        .invoke(
            "data.crosswalk_set",
            "dev:alice",
            json!({
                "entity": "document", "record_id": "doc-a", "system": "github",
                "external_id": "nonagenticai/conveyor#2784",
                "source": "development_project.issue_ref",
                "match_rule": "repo_issue_ref", "merged_into": "doc-root",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "a merge without approval is refused: {body}");
    assert!(body.to_string().contains("merged_into"), "{body}");
    let (status, body) = running
        .invoke(
            "data.crosswalk_set",
            "dev:alice",
            json!({
                "entity": "document", "record_id": "doc-a", "system": "github",
                "external_id": "nonagenticai/conveyor#2784",
                "source": "development_project.issue_ref",
                "match_rule": "repo_issue_ref", "approval_state": "approved",
                "approved_by": "alice", "approved_at": "2026-12-23T00:00:00Z",
                "merged_into": "doc-a",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "a self-merge is refused: {body}");
    assert!(body.to_string().contains("merged_into"), "{body}");

    // A machine principal may not approve a crosswalk entry.
    let agent_refusal = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: "data.crosswalk_set".to_owned(),
            input: json!({
                "entity": "document", "record_id": "doc-a", "system": "github",
                "external_id": "nonagenticai/conveyor#2784",
                "source": "development_project.issue_ref",
                "match_rule": "repo_issue_ref", "approval_state": "approved",
                "approved_by": "alice", "approved_at": "2026-12-23T00:00:00Z",
            }),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "agent".to_owned(),
            role: conveyor_auth::Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Internal,
            request_id: Some("rid-crosswalk-agent".to_owned()),
            trace_id: Some("trace-crosswalk-agent".to_owned()),
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None::<conveyor_actions::UsageContext>,
        },
    )
    .await
    .expect_err("a machine principal cannot approve a crosswalk entry");
    assert_eq!(agent_refusal.status, 403, "{agent_refusal:?}");
    assert_eq!(
        agent_refusal.code, "crosswalk_human_approval_required",
        "{agent_refusal:?}"
    );

    // The refusals wrote nothing: the seeded entry is still the one pending row.
    let (status, body) = running
        .invoke(
            "data.crosswalk_get",
            "dev:alice",
            json!({"entity": "document"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "data.crosswalk_get after refusals: {body}");
    let entries = output(&body)["entries"].as_array().expect("entries");
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["record_id"], "doc-a", "{entries:?}");
    assert_eq!(entries[0]["approval_state"], "pending", "{entries:?}");
    assert!(entries[0]["merged_into"].is_null(), "{entries:?}");

    running.shutdown().await;
}
