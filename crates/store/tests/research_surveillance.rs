//! R20-K of the research capability (conveyor#3423): the source surveillance check record.
//!
//! Suite: `conveyor-store --test integration research_surveillance` (cargo-guard on m4).
//!
//! @verify=R20.11 a surveillance check records the outcome and the detected change against the
//! source's previous content hash, reports a gone (404) source without withdrawing it, and the
//! source row stays intact.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::research_source::{
    NewResearchSource, NewSurveillanceCheck, source_get_tx, source_register_tx,
    surveillance_check_list_tx, surveillance_check_record_tx,
};
use serde_json::json;
use uuid::Uuid;

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

fn check_input(
    source_id: Uuid,
    user: Uuid,
    outcome: &str,
    http_status: Option<i32>,
    hash: Option<&str>,
) -> NewSurveillanceCheck {
    NewSurveillanceCheck {
        research_source_id: source_id,
        outcome: outcome.to_owned(),
        http_status,
        etag: None,
        last_modified: None,
        content_hash: hash.map(str::to_owned),
        detail: String::new(),
        checked_by: Some(user),
        checked_by_kind: "agent".to_owned(),
    }
}

#[tokio::test]
async fn surveillance_check_reports_change_and_never_auto_withdraws() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-surveillance").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let source = source_register_tx(
        &mut tx,
        tenant,
        &NewResearchSource {
            kind: "guideline".to_owned(),
            title: "National guideline".to_owned(),
            authors: json!([]),
            year: Some(2026),
            meta: json!({}),
            rights: json!({"store": true, "display": true}),
            origin: json!({"url": "https://example.test/guideline"}),
            source_id: None,
            document_id: None,
            created_by: Some(user),
            authority_level: Some("primary".to_owned()),
        },
    )
    .await
    .expect("register the source");
    assert_eq!(source.authority_level, "primary");

    let first_hash = "a1".repeat(32);
    let first = surveillance_check_record_tx(
        &mut tx,
        tenant,
        &check_input(source.id, user, "unchanged", Some(200), Some(&first_hash)),
    )
    .await
    .expect("record the first check");
    assert!(!first.change_detected);
    assert_eq!(first.previous_hash, None);

    let same = surveillance_check_record_tx(
        &mut tx,
        tenant,
        &check_input(source.id, user, "unchanged", Some(200), Some(&first_hash)),
    )
    .await
    .expect("record the unchanged check");
    assert!(!same.change_detected);
    assert_eq!(same.previous_hash.as_deref(), Some(first_hash.as_str()));

    let changed_hash = "b2".repeat(32);
    let changed = surveillance_check_record_tx(
        &mut tx,
        tenant,
        &check_input(source.id, user, "unchanged", Some(200), Some(&changed_hash)),
    )
    .await
    .expect("record the changed check");
    assert!(changed.change_detected, "a different hash is a change");
    assert_eq!(changed.previous_hash.as_deref(), Some(first_hash.as_str()));

    // A gone (404) source is reported as a change and never auto-withdrawn.
    let gone = surveillance_check_record_tx(
        &mut tx,
        tenant,
        &check_input(source.id, user, "gone", Some(404), None),
    )
    .await
    .expect("record the gone check");
    assert!(gone.change_detected);
    assert_eq!(gone.outcome, "gone");
    let source_after = source_get_tx(&mut tx, tenant, source.id)
        .await
        .expect("read the source after surveillance");
    assert_eq!(source_after.id, source.id);
    assert_eq!(source_after.authority_level, "primary");

    let listed = surveillance_check_list_tx(&mut tx, tenant, source.id, 50)
        .await
        .expect("list the checks");
    assert_eq!(listed.len(), 4);
    assert_eq!(listed[0].outcome, "gone");

    let refused_outcome = surveillance_check_record_tx(
        &mut tx,
        tenant,
        &check_input(source.id, user, "withdrawn", None, None),
    )
    .await;
    assert!(refused_outcome.is_err());
    let refused_hash = surveillance_check_record_tx(
        &mut tx,
        tenant,
        &check_input(source.id, user, "unchanged", None, Some("not-a-hash")),
    )
    .await;
    assert!(refused_hash.is_err());
    tx.rollback().await.expect("rollback");
}
