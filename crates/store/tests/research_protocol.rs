//! R2 of the research capability (conveyor#3423): the research source, the versioned lockable
//! protocol and the versioned sealable corpus.
//!
//! `cargo test -p conveyor-store --test integration research_protocol`.
//!
//! The vantage points are the store's: fixtures and the approved-gate rows run as the superuser
//! (the positive control), and every behaviour under test — RLS visibility, the lock effect,
//! the seal freeze, the runtime grant limits — runs as `conveyor_runtime` in a tenant-scoped
//! transaction.
//!
//! @verify=R2.1 a locked protocol version refuses amendment; an amendment is a new version.
//! @verify=R2.2 a sealed corpus version refuses member changes and returns its member hash list.
//! @verify=R2.3 cross-tenant reads of protocol/corpus rows return zero and unscoped writes are
//! refused by RLS.

use crate::support;

use conveyor_domain::compare::content_hash;
use conveyor_domain::{DeciderKind, Decision, TenantId};
use conveyor_store::approval::{ApprovalStoreError, record_decision_tx};
use conveyor_store::begin_scoped;
use conveyor_store::research_corpus::{
    NewCorpusMember, NewResearchCorpus, ResearchCorpusStoreError, corpus_add_member_tx,
    corpus_create_tx, corpus_get_by_key_tx, corpus_get_tx, corpus_latest_version_tx,
    corpus_members_list_tx, corpus_seal_tx, corpus_version_get_tx, corpus_version_list_tx,
};
use conveyor_store::research_protocol::{
    NewResearchProtocol, NewResearchProtocolVersion, ResearchProtocolStoreError,
    apply_protocol_lock_tx, protocol_create_tx, protocol_get_by_key_tx, protocol_get_tx,
    protocol_list_tx, protocol_lock_check_tx, protocol_locked_version_tx,
    protocol_version_create_tx, protocol_version_get_tx, protocol_version_list_tx,
};
use conveyor_store::research_source::{
    NewResearchSource, ResearchSourceStoreError, source_content_hash, source_get_tx,
    source_register_tx,
};
use serde_json::{Value, json};
use uuid::Uuid;

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

/// A document with a fixed content hash, seeded as the superuser.
async fn seed_document(
    db: &support::TestDb,
    tenant: Uuid,
    title: &str,
    hash: Option<&str>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash) VALUES ($1, $2, $3)
         RETURNING id",
    )
    .bind(tenant)
    .bind(title)
    .bind(hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed document")
}

/// A resolved approval row for the protocol-lock gate, seeded as the superuser.
async fn seed_approval(db: &support::TestDb, tenant: Uuid, status: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, 'research.protocol.lock', 'gate', $2)
         RETURNING id",
    )
    .bind(tenant)
    .bind(status)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed approval")
}

fn protocol_definition(note: &str) -> Value {
    json!({
        "question": {
            "note": note,
            "population": "adults with hypertension",
            "intervention": "telemonitoring",
            "comparison": "usual care",
            "outcomes": ["systolic blood pressure"],
            "timing": "12 months",
            "setting": "primary care"
        },
        "eligibility": {"include": ["randomised trials"], "exclude": ["paediatric"]},
        "outcomes": [{"key": "sbp", "kind": "continuous"}],
        "methods": {"synthesis": "random-effects meta-analysis"},
        "automation_policy": {"auto_exclusion": false}
    })
}

/// R2.1 — a locked protocol version is frozen; locking a new version supersedes the prior one;
/// a superseded version is never locked again; the gate is human-only.
#[tokio::test]
async fn locked_protocol_version_refuses_amendment_and_an_amendment_is_a_new_version() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-protocol").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let protocol = protocol_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocol {
            key: "hypertension-telemonitoring".to_owned(),
            title: "Telemonitoring in hypertension".to_owned(),
            description: "Systematic review protocol".to_owned(),
            project_id: Some(seeded.project),
            meta: json!({"field": "health-technology-assessment"}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the protocol");
    assert_eq!(protocol.status, "active");
    assert_eq!(protocol.project_id, Some(seeded.project));

    let definition_v1 = protocol_definition("v1");
    let v1 = protocol_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocolVersion {
            protocol_id: protocol.id,
            definition: definition_v1.clone(),
            created_by: Some(user),
        },
    )
    .await
    .expect("create v1");
    assert_eq!(v1.version_no, 1);
    assert_eq!(v1.status, "draft");
    assert_eq!(
        v1.content_hash,
        content_hash(&definition_v1),
        "the version pins the canonical content hash of its definition"
    );

    // A draft is lockable; the approved gate freezes it.
    let checked = protocol_lock_check_tx(&mut tx, tenant, v1.id)
        .await
        .expect("a draft version is lockable");
    assert_eq!(checked.id, v1.id);
    let approval_v1 = seed_approval(&db, seeded.tenant, "approved").await;
    let locked = apply_protocol_lock_tx(&mut tx, tenant, v1.id, approval_v1, Some(user))
        .await
        .expect("apply the approved lock");
    assert_eq!(locked.status, "locked");
    assert_eq!(locked.locked_by, Some(user));
    assert_eq!(locked.approval_id, Some(approval_v1));
    assert!(locked.locked_at.is_some(), "the lock records its instant");
    assert_eq!(
        locked.content_hash, v1.content_hash,
        "the hash is unchanged"
    );
    assert_eq!(
        locked.definition, definition_v1,
        "the statement is unchanged"
    );
    let current = protocol_locked_version_tx(&mut tx, tenant, protocol.id)
        .await
        .expect("read the locked version")
        .expect("one locked version");
    assert_eq!(current.id, v1.id);

    // Locking an already-locked version is a no-op that returns the row.
    let again = apply_protocol_lock_tx(&mut tx, tenant, v1.id, approval_v1, Some(user))
        .await
        .expect("a repeated apply is a no-op");
    assert_eq!(again.status, "locked");
    assert_eq!(again.id, v1.id);

    // A locked version is not lockable again through a new request.
    let refused = protocol_lock_check_tx(&mut tx, tenant, v1.id).await;
    assert!(
        matches!(
            refused,
            Err(ResearchProtocolStoreError::VersionNotDraft(ref status)) if status == "locked"
        ),
        "a locked version is not a draft: {refused:?}"
    );

    // The amendment is a new version: v2 draft, then its own approved lock supersedes v1.
    let definition_v2 = protocol_definition("v2");
    let v2 = protocol_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocolVersion {
            protocol_id: protocol.id,
            definition: definition_v2.clone(),
            created_by: Some(user),
        },
    )
    .await
    .expect("create v2");
    assert_eq!(v2.version_no, 2);
    assert_eq!(v2.status, "draft");
    assert_eq!(v2.content_hash, content_hash(&definition_v2));
    assert_ne!(
        v2.content_hash, v1.content_hash,
        "the amendment changed the statement"
    );
    let approval_v2 = seed_approval(&db, seeded.tenant, "approved").await;
    let v2 = apply_protocol_lock_tx(&mut tx, tenant, v2.id, approval_v2, Some(user))
        .await
        .expect("lock v2");
    assert_eq!(v2.status, "locked");

    let old = protocol_version_get_tx(&mut tx, tenant, v1.id)
        .await
        .expect("read v1");
    assert_eq!(
        old.status, "superseded",
        "the prior locked version is superseded"
    );
    assert_eq!(old.definition, definition_v1, "history keeps its statement");
    assert_eq!(old.content_hash, v1.content_hash, "history keeps its hash");
    let current = protocol_locked_version_tx(&mut tx, tenant, protocol.id)
        .await
        .expect("read the locked version")
        .expect("one locked version");
    assert_eq!(current.id, v2.id, "v2 is the protocol's locked version");
    let versions = protocol_version_list_tx(&mut tx, tenant, protocol.id)
        .await
        .expect("list the versions");
    assert_eq!(versions.len(), 2);
    assert_eq!(versions[0].version_no, 2);
    assert_eq!(versions[0].status, "locked");
    assert_eq!(versions[1].status, "superseded");

    // A superseded version is immutable history and is never locked again.
    let superseded = protocol_lock_check_tx(&mut tx, tenant, v1.id).await;
    assert!(
        matches!(
            superseded,
            Err(ResearchProtocolStoreError::VersionSuperseded)
        ),
        "a superseded version cannot be locked: {superseded:?}"
    );
    let relock = apply_protocol_lock_tx(&mut tx, tenant, v1.id, approval_v1, Some(user)).await;
    assert!(
        matches!(relock, Err(ResearchProtocolStoreError::VersionSuperseded)),
        "a superseded version is not re-locked: {relock:?}"
    );
    tx.commit().await.expect("commit");

    // The runtime role cannot rewrite a protocol version's statement: the database refuses
    // the UPDATE (the grants withdraw UPDATE on the content columns).
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let rewrite = sqlx::query(
        "UPDATE research_protocol_version SET definition = '{}'::jsonb
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(v2.id)
    .execute(&mut *tx)
    .await;
    assert!(
        rewrite.is_err(),
        "the runtime role must not rewrite a protocol version statement: {rewrite:?}"
    );
    let _ = tx.rollback().await;

    // The lock gate is human-only: a rule/agent decision on a pending lock gate is refused
    // and writes no decision row.
    let pending = seed_approval(&db, seeded.tenant, "pending").await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let mut machine = Decision::approve(seeded.other_user);
    machine.decided_by_kind = DeciderKind::Rule;
    let refused = record_decision_tx(&mut tx, tenant, pending, &machine, false).await;
    assert!(
        matches!(refused, Err(ApprovalStoreError::HumanOnlyGate { ref gate }) if gate == "research.protocol.lock"),
        "a machine cannot decide research.protocol.lock: {refused:?}"
    );
    let _ = tx.rollback().await;
}

/// R2.2 — a sealed corpus version refuses member changes, pins every member hash and returns
/// its member hash list; an amendment opens the next version from the sealed member set.
#[tokio::test]
async fn sealed_corpus_version_refuses_member_changes_and_returns_its_member_hash_list() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-corpus").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;

    let document_hash = "ab".repeat(32);
    let document_id = seed_document(&db, seeded.tenant, "Trial report", Some(&document_hash)).await;
    let unhashed_document = seed_document(&db, seeded.tenant, "Pending upload", None).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let source = source_register_tx(
        &mut tx,
        tenant,
        &NewResearchSource {
            kind: "journal_article".to_owned(),
            title: "Telemonitoring in hypertension: a randomised trial".to_owned(),
            authors: json!(["A. Author", "B. Author"]),
            year: Some(2024),
            meta: json!({"doi": "10.1000/example.1", "pmid": "12345678"}),
            rights: json!({"store": true, "process": true, "display": true, "export": true,
                           "redistribute": false, "licence": "CC-BY-NC"}),
            origin: json!({"url": "https://example.org/article", "retrieved_at": "2026-12-01T00:00:00Z"}),
            source_id: None,
            document_id: Some(document_id),
            created_by: Some(user),
            authority_level: None,
        },
    )
    .await
    .expect("register the research source");
    assert_eq!(
        source.content_hash,
        source_content_hash(&NewResearchSource {
            kind: "journal_article".to_owned(),
            title: "Telemonitoring in hypertension: a randomised trial".to_owned(),
            authors: json!(["A. Author", "B. Author"]),
            year: Some(2024),
            meta: json!({"doi": "10.1000/example.1", "pmid": "12345678"}),
            rights: json!({"store": true, "process": true, "display": true, "export": true,
                           "redistribute": false, "licence": "CC-BY-NC"}),
            origin: json!({"url": "https://example.org/article", "retrieved_at": "2026-12-01T00:00:00Z"}),
            source_id: None,
            document_id: Some(document_id),
            created_by: Some(user),
            authority_level: None,
        }),
        "the source pins the canonical hash of the bibliographic record"
    );

    let (corpus, v1) = corpus_create_tx(
        &mut tx,
        tenant,
        &NewResearchCorpus {
            key: "hypertension-trials".to_owned(),
            title: "Hypertension trials".to_owned(),
            description: "Included studies".to_owned(),
            project_id: Some(seeded.project),
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the corpus");
    assert_eq!(v1.version_no, 1);
    assert_eq!(v1.status, "open");
    assert_eq!(v1.content_hash, None);

    // Two members: the research source (with its document) and a bare document.
    let (_, member_one) = corpus_add_member_tx(
        &mut tx,
        tenant,
        &NewCorpusMember {
            corpus_id: corpus.id,
            version_id: None,
            research_source_id: Some(source.id),
            document_id: None,
            source_id: None,
            note: "primary trial".to_owned(),
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await
    .expect("add the research source member");
    assert_eq!(member_one.ordinal, 0);
    assert_eq!(member_one.corpus_version_id, v1.id);
    assert_eq!(
        member_one.content_hash, None,
        "an open member pins no hash yet"
    );
    let (_, member_two) = corpus_add_member_tx(
        &mut tx,
        tenant,
        &NewCorpusMember {
            corpus_id: corpus.id,
            version_id: None,
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            note: "full text".to_owned(),
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await
    .expect("add the document member");
    assert_eq!(member_two.ordinal, 1);

    // A member naming nothing is refused.
    let empty_member = corpus_add_member_tx(
        &mut tx,
        tenant,
        &NewCorpusMember {
            corpus_id: corpus.id,
            version_id: None,
            research_source_id: None,
            document_id: None,
            source_id: None,
            note: String::new(),
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await;
    assert!(
        matches!(empty_member, Err(ResearchCorpusStoreError::Invalid(_))),
        "a member names at least one record: {empty_member:?}"
    );

    // Seal: every member is pinned and the hash list is recorded.
    let sealed = corpus_seal_tx(&mut tx, tenant, corpus.id, None, Some(user))
        .await
        .expect("seal the corpus");
    assert_eq!(sealed.version.status, "sealed");
    assert_eq!(sealed.version.sealed_by, Some(user));
    assert!(sealed.version.sealed_at.is_some());
    let hashes = sealed
        .version
        .member_hashes
        .as_array()
        .expect("the member hash list is an array");
    assert_eq!(hashes.len(), 2, "one pinned hash per member");
    assert_eq!(hashes[0]["member_id"], json!(member_one.id));
    assert_eq!(hashes[0]["content_hash"], json!(source.content_hash));
    assert_eq!(hashes[1]["member_id"], json!(member_two.id));
    assert_eq!(hashes[1]["content_hash"], json!(document_hash));
    assert_eq!(
        sealed.version.content_hash.as_deref(),
        Some(content_hash(&sealed.version.member_hashes).as_str()),
        "the sealed version pins the canonical hash of its member hash list"
    );
    for member in &sealed.members {
        assert!(
            member
                .content_hash
                .as_deref()
                .is_some_and(|h| h.len() == 64),
            "every sealed member carries its pinned hash"
        );
    }

    // A sealed version refuses member changes: the store refuses an explicit add ...
    let refused = corpus_add_member_tx(
        &mut tx,
        tenant,
        &NewCorpusMember {
            corpus_id: corpus.id,
            version_id: Some(v1.id),
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            note: String::new(),
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await;
    assert!(
        matches!(refused, Err(ResearchCorpusStoreError::VersionSealed)),
        "a sealed corpus version refuses member changes: {refused:?}"
    );
    // Sealing the already-sealed version again returns it unchanged.
    let resealed = corpus_seal_tx(&mut tx, tenant, corpus.id, Some(v1.id), Some(user))
        .await
        .expect("a repeated seal is a no-op");
    assert_eq!(resealed.version.content_hash, sealed.version.content_hash);
    assert_eq!(resealed.members.len(), 2);
    tx.commit().await.expect("commit the seal");

    // ... and the database trigger refuses the write itself. A refused statement aborts its
    // transaction, so each forged write runs in its own scoped transaction and is rolled back.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let forged_member = sqlx::query(
        "INSERT INTO research_corpus_member
             (tenant_id, corpus_version_id, ordinal, document_id, note)
         VALUES ($1, $2, 9, $3, '')",
    )
    .bind(tenant.as_uuid())
    .bind(v1.id)
    .bind(document_id)
    .execute(&mut *tx)
    .await;
    assert!(
        forged_member
            .as_ref()
            .is_err_and(|error| error.to_string().contains("sealed")),
        "the sealed-version trigger refuses a direct member insert: {forged_member:?}"
    );
    let _ = tx.rollback().await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let rewritten = sqlx::query(
        "UPDATE research_corpus_version SET content_hash = $3
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(v1.id)
    .bind("cd".repeat(32))
    .execute(&mut *tx)
    .await;
    assert!(
        rewritten
            .as_ref()
            .is_err_and(|error| error.to_string().contains("sealed")),
        "the sealed-version trigger refuses a rewritten seal hash: {rewritten:?}"
    );
    let _ = tx.rollback().await;

    // An amendment is a new version: adding without a version id opens v2 from the sealed
    // member set and adds to it; v1 stays sealed with its two pinned members.
    let third_document =
        seed_document(&db, seeded.tenant, "Third document", Some(&"44".repeat(32))).await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (v2, member_three) = corpus_add_member_tx(
        &mut tx,
        tenant,
        &NewCorpusMember {
            corpus_id: corpus.id,
            version_id: None,
            research_source_id: None,
            document_id: Some(third_document),
            source_id: None,
            note: "third report".to_owned(),
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await
    .expect("amend the corpus");
    assert_eq!(v2.version_no, 2, "the amendment opens the next version");
    assert_eq!(v2.status, "open");
    assert_eq!(v2.id, member_three.corpus_version_id);
    assert_eq!(
        member_three.ordinal, 2,
        "the sealed members are carried forward"
    );
    let v2_members = corpus_members_list_tx(&mut tx, tenant, v2.id)
        .await
        .expect("list v2 members");
    assert_eq!(v2_members.len(), 3);
    assert_eq!(v2_members[0].research_source_id, Some(source.id));
    assert_eq!(v2_members[1].document_id, Some(document_id));
    assert_eq!(v2_members[2].document_id, Some(third_document));
    assert!(
        v2_members
            .iter()
            .all(|member| member.content_hash.is_none()),
        "the new version is re-sealed, never inheriting a seal"
    );
    let v1_after = corpus_version_get_tx(&mut tx, tenant, v1.id)
        .await
        .expect("read v1");
    assert_eq!(v1_after.status, "sealed");
    assert_eq!(v1_after.content_hash, sealed.version.content_hash);
    let v1_members = corpus_members_list_tx(&mut tx, tenant, v1.id)
        .await
        .expect("list v1 members");
    assert_eq!(v1_members.len(), 2, "v1 keeps its two sealed members");

    // Sealing v2 pins all three; the two versions keep distinct seal hashes.
    let sealed_v2 = corpus_seal_tx(&mut tx, tenant, corpus.id, None, Some(user))
        .await
        .expect("seal v2");
    assert_eq!(sealed_v2.version.version_no, 2);
    assert_eq!(sealed_v2.members.len(), 3);
    assert_ne!(
        sealed_v2.version.content_hash, sealed.version.content_hash,
        "the amended version seals its own member hash list"
    );

    // A document without a content hash cannot be pinned: the seal refuses it.
    let (other, _) = corpus_create_tx(
        &mut tx,
        tenant,
        &NewResearchCorpus {
            key: "unhashed-documents".to_owned(),
            title: "Unhashed documents".to_owned(),
            description: String::new(),
            project_id: None,
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the second corpus");
    corpus_add_member_tx(
        &mut tx,
        tenant,
        &NewCorpusMember {
            corpus_id: other.id,
            version_id: None,
            research_source_id: None,
            document_id: Some(unhashed_document),
            source_id: None,
            note: String::new(),
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await
    .expect("add the unhashed document");
    let no_hash = corpus_seal_tx(&mut tx, tenant, other.id, None, Some(user)).await;
    assert!(
        matches!(no_hash, Err(ResearchCorpusStoreError::DocumentWithoutHash)),
        "a document with no content hash cannot be pinned at seal: {no_hash:?}"
    );
    tx.commit().await.expect("commit");
}

/// R2.3 — cross-tenant reads return zero rows; unscoped writes are refused by RLS.
#[tokio::test]
async fn cross_tenant_reads_return_zero_and_unscoped_writes_are_refused_by_rls() {
    let db = support::TestDb::fresh().await;
    let a = support::seed_tenant(&db.super_pool, "research-rls-a").await;
    let b = support::seed_tenant(&db.super_pool, "research-rls-b").await;
    let tenant_a = tenant_of(&a);
    let tenant_b = tenant_of(&b);
    let document_id = seed_document(&db, a.tenant, "A document", Some(&"11".repeat(32))).await;

    let mut tx = begin_scoped(&db.runtime, tenant_a).await.expect("scope A");
    let source = source_register_tx(
        &mut tx,
        tenant_a,
        &NewResearchSource {
            kind: "report".to_owned(),
            title: "Tenant A report".to_owned(),
            authors: json!([]),
            year: Some(2025),
            meta: json!({}),
            rights: json!({}),
            origin: json!({}),
            source_id: None,
            document_id: Some(document_id),
            created_by: Some(a.user),
            authority_level: None,
        },
    )
    .await
    .expect("register A's source");
    let protocol = protocol_create_tx(
        &mut tx,
        tenant_a,
        &NewResearchProtocol {
            key: "a-protocol".to_owned(),
            title: "A protocol".to_owned(),
            description: String::new(),
            project_id: None,
            meta: json!({}),
            created_by: Some(a.user),
        },
    )
    .await
    .expect("create A's protocol");
    let version = protocol_version_create_tx(
        &mut tx,
        tenant_a,
        &NewResearchProtocolVersion {
            protocol_id: protocol.id,
            definition: protocol_definition("a"),
            created_by: Some(a.user),
        },
    )
    .await
    .expect("create A's protocol version");
    let (corpus, corpus_version) = corpus_create_tx(
        &mut tx,
        tenant_a,
        &NewResearchCorpus {
            key: "a-corpus".to_owned(),
            title: "A corpus".to_owned(),
            description: String::new(),
            project_id: None,
            meta: json!({}),
            created_by: Some(a.user),
        },
    )
    .await
    .expect("create A's corpus");
    corpus_add_member_tx(
        &mut tx,
        tenant_a,
        &NewCorpusMember {
            corpus_id: corpus.id,
            version_id: None,
            research_source_id: Some(source.id),
            document_id: None,
            source_id: None,
            note: String::new(),
            meta: json!({}),
            created_by: Some(a.user),
        },
    )
    .await
    .expect("add A's corpus member");
    tx.commit().await.expect("commit A");

    // Tenant B's scoped transaction sees none of tenant A's rows.
    let mut tx_b = begin_scoped(&db.runtime, tenant_b).await.expect("scope B");
    let hidden_source = source_get_tx(&mut tx_b, tenant_b, source.id).await;
    assert!(
        matches!(hidden_source, Err(ResearchSourceStoreError::NotFound(_))),
        "a research source is invisible across tenants: {hidden_source:?}"
    );
    let hidden_protocol = protocol_get_tx(&mut tx_b, tenant_b, protocol.id).await;
    assert!(
        matches!(
            hidden_protocol,
            Err(ResearchProtocolStoreError::NotFound(_))
        ),
        "a protocol is invisible across tenants: {hidden_protocol:?}"
    );
    let hidden_by_key = protocol_get_by_key_tx(&mut tx_b, tenant_b, "a-protocol").await;
    assert!(
        matches!(hidden_by_key, Err(ResearchProtocolStoreError::NotFound(_))),
        "a protocol key is invisible across tenants: {hidden_by_key:?}"
    );
    let hidden_version = protocol_version_get_tx(&mut tx_b, tenant_b, version.id).await;
    assert!(
        matches!(hidden_version, Err(ResearchProtocolStoreError::NotFound(_))),
        "a protocol version is invisible across tenants: {hidden_version:?}"
    );
    assert!(
        protocol_list_tx(&mut tx_b, tenant_b, None, 50)
            .await
            .expect("list B's protocols")
            .is_empty(),
        "B's protocol list is empty"
    );
    assert!(
        protocol_version_list_tx(&mut tx_b, tenant_b, protocol.id)
            .await
            .expect("list versions in B's scope")
            .is_empty(),
        "A's protocol versions are invisible to B"
    );
    let hidden_corpus = corpus_get_tx(&mut tx_b, tenant_b, corpus.id).await;
    assert!(
        matches!(hidden_corpus, Err(ResearchCorpusStoreError::NotFound(_))),
        "a corpus is invisible across tenants: {hidden_corpus:?}"
    );
    let hidden_corpus_by_key = corpus_get_by_key_tx(&mut tx_b, tenant_b, "a-corpus").await;
    assert!(
        matches!(
            hidden_corpus_by_key,
            Err(ResearchCorpusStoreError::NotFound(_))
        ),
        "a corpus key is invisible across tenants: {hidden_corpus_by_key:?}"
    );
    assert!(
        corpus_version_list_tx(&mut tx_b, tenant_b, corpus.id)
            .await
            .expect("list versions in B's scope")
            .is_empty(),
        "A's corpus versions are invisible to B"
    );
    assert!(
        corpus_members_list_tx(&mut tx_b, tenant_b, corpus_version.id)
            .await
            .expect("list members in B's scope")
            .is_empty(),
        "A's corpus members are invisible to B"
    );
    assert!(
        corpus_latest_version_tx(&mut tx_b, tenant_b, corpus.id)
            .await
            .expect("read latest in B's scope")
            .is_none(),
        "A's latest corpus version is invisible to B"
    );
    tx_b.rollback().await.expect("rollback B");

    // An unscoped write (a runtime transaction with no tenant GUC) is refused by RLS.
    let mut unscoped = db.runtime.begin().await.expect("open unscoped");
    let refused = sqlx::query(
        "INSERT INTO research_protocol (tenant_id, key, title) VALUES ($1, 'unscoped', 'Unscoped')",
    )
    .bind(a.tenant)
    .execute(&mut *unscoped)
    .await;
    assert!(
        refused
            .as_ref()
            .is_err_and(|error| error.to_string().contains("row-level security")),
        "an unscoped protocol insert is refused by RLS: {refused:?}"
    );
    let _ = unscoped.rollback().await;

    // A write scoped to tenant A naming tenant B's id is refused by WITH CHECK.
    let mut tx_a = begin_scoped(&db.runtime, tenant_a).await.expect("scope A");
    let forged = sqlx::query(
        "INSERT INTO research_corpus (tenant_id, key, title) VALUES ($1, 'forged', 'Forged')",
    )
    .bind(b.tenant)
    .execute(&mut *tx_a)
    .await;
    assert!(
        forged
            .as_ref()
            .is_err_and(|error| error.to_string().contains("row-level security")),
        "a cross-tenant corpus insert is refused by RLS WITH CHECK: {forged:?}"
    );
    let _ = tx_a.rollback().await;

    // Tenant B can register its own rows in its own scope (the positive control).
    let mut tx_b = begin_scoped(&db.runtime, tenant_b).await.expect("scope B");
    let own = protocol_create_tx(
        &mut tx_b,
        tenant_b,
        &NewResearchProtocol {
            key: "a-protocol".to_owned(),
            title: "B's own protocol with the same key".to_owned(),
            description: String::new(),
            project_id: None,
            meta: json!({}),
            created_by: Some(b.user),
        },
    )
    .await
    .expect("B registers its own protocol under the same key");
    assert_ne!(own.id, protocol.id);
    tx_b.commit().await.expect("commit B");
}

/// R2 (schema) — the six new tables carry ENABLE + FORCE RLS and the tenant_isolation policy.
#[tokio::test]
async fn research_protocol_tables_force_rls() {
    let db = support::TestDb::fresh().await;
    for table in [
        "research_source",
        "research_protocol",
        "research_protocol_version",
        "research_corpus",
        "research_corpus_version",
        "research_corpus_member",
    ] {
        let (enabled, forced): (bool, bool) = sqlx::query_as(
            "SELECT relrowsecurity, relforcerowsecurity FROM pg_class
              WHERE relname = $1 AND relnamespace = 'public'::regnamespace",
        )
        .bind(table)
        .fetch_one(&db.super_pool)
        .await
        .unwrap_or_else(|error| panic!("{table}: pg_class: {error}"));
        assert!(enabled, "{table}: ENABLE ROW LEVEL SECURITY is missing");
        assert!(forced, "{table}: FORCE ROW LEVEL SECURITY is missing");
        let policies: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_policies
              WHERE schemaname = 'public' AND tablename = $1
                AND policyname = 'tenant_isolation'",
        )
        .bind(table)
        .fetch_one(&db.super_pool)
        .await
        .expect("pg_policies");
        assert_eq!(
            policies, 1,
            "{table}: the tenant_isolation policy is missing"
        );
    }
}

/// R20-AUDIT-17 — the same target cannot join one corpus version twice.
#[tokio::test]
async fn a_corpus_version_refuses_a_duplicate_member() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-corpus-duplicate").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let document_id =
        seed_document(&db, seeded.tenant, "Trial report", Some(&"ab".repeat(32))).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (corpus, _v1) = corpus_create_tx(
        &mut tx,
        tenant,
        &NewResearchCorpus {
            key: "duplicate-member".to_owned(),
            title: "Duplicate member".to_owned(),
            description: "R20-AUDIT-17".to_owned(),
            project_id: Some(seeded.project),
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await
    .expect("create the corpus");
    corpus_add_member_tx(
        &mut tx,
        tenant,
        &NewCorpusMember {
            corpus_id: corpus.id,
            version_id: None,
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            note: "first".to_owned(),
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await
    .expect("add the first member");
    let duplicate = corpus_add_member_tx(
        &mut tx,
        tenant,
        &NewCorpusMember {
            corpus_id: corpus.id,
            version_id: None,
            research_source_id: None,
            document_id: Some(document_id),
            source_id: None,
            note: "same target again".to_owned(),
            meta: json!({}),
            created_by: Some(user),
        },
    )
    .await;
    assert!(
        matches!(duplicate, Err(ResearchCorpusStoreError::Invalid(_))),
        "the same target cannot join one corpus version twice: {duplicate:?}"
    );
    tx.rollback().await.expect("rollback");
}

// ── R20-I — terminology release pinning and the release diff ──────────────────────────────

use conveyor_store::research_terminology_mapping::{
    ResearchMappingStoreError, mapping_diff_tx, mapping_get_tx,
};

async fn seed_release_approval(db: &support::TestDb, tenant: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, 'research.claim.accept', 'gate', 'approved')
         RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed claim approval")
}

/// One accepted mapping claim and its release-pinned mapping row, seeded as the superuser.
#[allow(clippy::too_many_arguments)]
async fn seed_pinned_mapping(
    db: &support::TestDb,
    tenant: Uuid,
    project_id: Uuid,
    protocol_version_id: Uuid,
    user: Uuid,
    from_code: &str,
    to_code: &str,
    from_release: &str,
    relation: &str,
) -> Uuid {
    let approval_id = seed_release_approval(db, tenant).await;
    let statement = format!("{from_code}@{from_release} -> {to_code}");
    let hash = content_hash(&json!({"statement": statement}));
    let claim_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_claim
             (tenant_id, protocol_version_id, kind, statement, assertion_basis, content_hash,
              state, accepted_by, accepted_at, approval_id)
         VALUES ($1, $2, 'mapping', $3, 'evidence', $4, 'accepted', $5, now(), $6)
         RETURNING id",
    )
    .bind(tenant)
    .bind(protocol_version_id)
    .bind(&statement)
    .bind(&hash)
    .bind(user)
    .bind(approval_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed accepted mapping claim");
    sqlx::query_scalar(
        "INSERT INTO research_terminology_mapping
             (tenant_id, project_id, claim_id, from_vocabulary, from_code, from_system,
              from_release, to_vocabulary, to_code, to_system, to_release, relation, method,
              confidence)
         VALUES ($1, $2, $3, 'icd11', $4, 'icd11', $5, 'snomed', $6, 'snomed', '2024', $7,
                 'expert_panel', 0.8)
         RETURNING id",
    )
    .bind(tenant)
    .bind(project_id)
    .bind(claim_id)
    .bind(from_code)
    .bind(from_release)
    .bind(to_code)
    .bind(relation)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed pinned mapping")
}

/// R20.9 — a mapping's release pin round-trips and `mapping_diff_tx` reports added, removed,
/// changed and unchanged mappings between two releases of one system, counting only accepted
/// mappings of the named project.
#[tokio::test]
async fn mapping_release_diff_reports_added_removed_and_changed() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-release-diff").await;
    let tenant = tenant_of(&seeded);
    let (protocol_id, version_id) = {
        let protocol_id: Uuid = sqlx::query_scalar(
            "INSERT INTO research_protocol (tenant_id, key, title, project_id)
             VALUES ($1, 'release-diff', 'Release diff', $2) RETURNING id",
        )
        .bind(seeded.tenant)
        .bind(seeded.project)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed protocol");
        let approval_id: Uuid = sqlx::query_scalar(
            "INSERT INTO approval (tenant_id, gate, kind, status)
             VALUES ($1, 'research.protocol.lock', 'gate', 'approved') RETURNING id",
        )
        .bind(seeded.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed protocol approval");
        let definition = json!({"question": "Release diff"});
        let version_id: Uuid = sqlx::query_scalar(
            "INSERT INTO research_protocol_version
                 (tenant_id, protocol_id, version_no, definition, content_hash, status,
                  locked_by, locked_at, approval_id)
             VALUES ($1, $2, 1, $3, $4, 'locked', $5, now(), $6) RETURNING id",
        )
        .bind(seeded.tenant)
        .bind(protocol_id)
        .bind(&definition)
        .bind(content_hash(&definition))
        .bind(seeded.user)
        .bind(approval_id)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed protocol version");
        (protocol_id, version_id)
    };
    let _ = protocol_id;

    // 2024: 1A -> X1 exact, 1B -> X2 exact. 2025: 1A -> X1 broader (changed), 1B removed,
    // 1C -> X3 added.
    let kept = seed_pinned_mapping(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        seeded.user,
        "1A",
        "X1",
        "2024",
        "exact",
    )
    .await;
    seed_pinned_mapping(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        seeded.user,
        "1B",
        "X2",
        "2024",
        "exact",
    )
    .await;
    seed_pinned_mapping(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        seeded.user,
        "1A",
        "X1",
        "2025",
        "broader",
    )
    .await;
    seed_pinned_mapping(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        seeded.user,
        "1C",
        "X3",
        "2025",
        "exact",
    )
    .await;

    // The pin round-trips through the read path.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = mapping_get_tx(&mut tx, tenant, kept)
        .await
        .expect("mapping_get_tx");
    assert_eq!(row.from_system.as_deref(), Some("icd11"));
    assert_eq!(row.from_release.as_deref(), Some("2024"));
    assert_eq!(row.to_system.as_deref(), Some("snomed"));
    assert_eq!(row.to_release.as_deref(), Some("2024"));

    let diff = mapping_diff_tx(&mut tx, tenant, seeded.project, "icd11", "2024", "2025")
        .await
        .expect("mapping_diff_tx");
    tx.rollback().await.expect("rollback");

    assert_eq!(diff.release_a, "2024");
    assert_eq!(diff.release_b, "2025");
    assert_eq!(
        diff.added
            .iter()
            .map(|entry| entry.from_code.as_str())
            .collect::<Vec<_>>(),
        vec!["1C"]
    );
    assert_eq!(
        diff.removed
            .iter()
            .map(|entry| entry.from_code.as_str())
            .collect::<Vec<_>>(),
        vec!["1B"]
    );
    assert_eq!(diff.changed.len(), 1);
    assert_eq!(diff.changed[0].before.relation, "exact");
    assert_eq!(diff.changed[0].after.relation, "broader");
    assert_eq!(diff.unchanged, 0);

    // An empty system is refused by store validation.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused = mapping_diff_tx(&mut tx, tenant, seeded.project, " ", "2024", "2025").await;
    tx.rollback().await.expect("rollback");
    assert!(matches!(
        refused,
        Err(ResearchMappingStoreError::Invalid(_))
    ));
}
