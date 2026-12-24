//! R20-G of the research capability (conveyor#3423): the ResearchObject study grouping.
//!
//! Suite: `conveyor-store --test integration research_object` (cargo-guard on m4).
//!
//! @verify=R20.7 a research object carries exactly one primary report and included-only
//! members; a report without a citing research_evidence row is refused, and reads return the
//! members primary first.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::research_object::{
    NewObjectMember, NewResearchObject, ResearchObjectStoreError, object_add_member_tx,
    object_create_tx, object_get_tx, object_list_tx,
};
use conveyor_store::research_protocol::{
    NewResearchProtocol, NewResearchProtocolVersion, protocol_create_tx, protocol_version_create_tx,
};
use serde_json::json;
use uuid::Uuid;

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

async fn seed_cited_document(
    db: &support::TestDb,
    tenant: Uuid,
    title: &str,
    cited: bool,
) -> (Uuid, Option<Uuid>) {
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant)
    .bind(title)
    .bind("ab".repeat(32))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed document");
    if !cited {
        return (document_id, None);
    }
    let evidence_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence
             (tenant_id, document_id, locator, selector, quote, content_hash)
         VALUES ($1, $2, 'p. 1', '{}'::jsonb, 'quote', $3) RETURNING id",
    )
    .bind(tenant)
    .bind(document_id)
    .bind("cd".repeat(32))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed evidence");
    (document_id, Some(evidence_id))
}

/// R20.7 — one primary report, included-only membership, the citation precondition and the
/// member reads.
#[tokio::test]
async fn research_object_groups_one_primary_report_and_refuses_an_uncited_member() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-object").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let (primary_doc, _) = seed_cited_document(&db, seeded.tenant, "Primary report", true).await;
    let (second_doc, _) = seed_cited_document(&db, seeded.tenant, "Second report", true).await;
    let (uncited_doc, _) = seed_cited_document(&db, seeded.tenant, "Uncited report", false).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let protocol = protocol_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocol {
            key: "study-group".to_owned(),
            title: "Study group".to_owned(),
            description: String::new(),
            project_id: Some(seeded.project),
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the protocol");
    let version = protocol_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocolVersion {
            protocol_id: protocol.id,
            definition: json!({"question": {"text": "what does the study show"}}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the protocol version");

    let object = object_create_tx(
        &mut tx,
        tenant,
        &NewResearchObject {
            project_id: seeded.project,
            protocol_version_id: version.id,
            title: "Trial 1".to_owned(),
            description: "one study".to_owned(),
            meta: json!({}),
            created_by: Some(user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("create the research object");
    assert_eq!(object.title, "Trial 1");

    // An uncited report cannot join.
    let uncited = object_add_member_tx(
        &mut tx,
        tenant,
        &NewObjectMember {
            object_id: object.id,
            role: "included".to_owned(),
            document_id: Some(uncited_doc),
            research_source_id: None,
            evidence_id: None,
            note: String::new(),
            created_by: Some(user),
        },
    )
    .await;
    assert!(
        matches!(uncited, Err(ResearchObjectStoreError::Invalid(_))),
        "an uncited report is refused: {uncited:?}"
    );

    // The primary report joins once.
    object_add_member_tx(
        &mut tx,
        tenant,
        &NewObjectMember {
            object_id: object.id,
            role: "primary".to_owned(),
            document_id: Some(primary_doc),
            research_source_id: None,
            evidence_id: None,
            note: "primary".to_owned(),
            created_by: Some(user),
        },
    )
    .await
    .expect("add the primary report");
    let second_primary = object_add_member_tx(
        &mut tx,
        tenant,
        &NewObjectMember {
            object_id: object.id,
            role: "primary".to_owned(),
            document_id: Some(second_doc),
            research_source_id: None,
            evidence_id: None,
            note: String::new(),
            created_by: Some(user),
        },
    )
    .await;
    assert!(
        matches!(second_primary, Err(ResearchObjectStoreError::PrimaryExists)),
        "one primary report only: {second_primary:?}"
    );
    object_add_member_tx(
        &mut tx,
        tenant,
        &NewObjectMember {
            object_id: object.id,
            role: "included".to_owned(),
            document_id: Some(second_doc),
            research_source_id: None,
            evidence_id: None,
            note: "included".to_owned(),
            created_by: Some(user),
        },
    )
    .await
    .expect("add an included report");
    let duplicate = object_add_member_tx(
        &mut tx,
        tenant,
        &NewObjectMember {
            object_id: object.id,
            role: "included".to_owned(),
            document_id: Some(second_doc),
            research_source_id: None,
            evidence_id: None,
            note: String::new(),
            created_by: Some(user),
        },
    )
    .await;
    assert!(
        matches!(duplicate, Err(ResearchObjectStoreError::MemberExists)),
        "a report joins once: {duplicate:?}"
    );
    // An excluded role is not in the vocabulary.
    let excluded = object_add_member_tx(
        &mut tx,
        tenant,
        &NewObjectMember {
            object_id: object.id,
            role: "excluded".to_owned(),
            document_id: Some(second_doc),
            research_source_id: None,
            evidence_id: None,
            note: String::new(),
            created_by: Some(user),
        },
    )
    .await;
    assert!(matches!(
        excluded,
        Err(ResearchObjectStoreError::Invalid(_))
    ));

    let view = object_get_tx(&mut tx, tenant, object.id)
        .await
        .expect("read the object")
        .expect("the object exists");
    let members = view.members.as_array().expect("members array");
    assert_eq!(members.len(), 2);
    assert_eq!(members[0]["role"], json!("primary"), "primary first");
    assert_eq!(members[1]["role"], json!("included"));

    let listed = object_list_tx(&mut tx, tenant, Some(seeded.project), 50)
        .await
        .expect("list objects");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, object.id);
    tx.rollback().await.expect("rollback");
}
