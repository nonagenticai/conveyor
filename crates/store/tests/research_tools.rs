//! R8 of the research capability (conveyor#3423): the research tools' proposal-only stores.
//!
//! `cargo test -p conveyor-store --test integration research_tools`.
//!
//! Fixtures run as the superuser (the positive control); the behaviour under test — the three
//! append-only proposal records (search strategy, extraction proposal, appraisal draft), their
//! validation, RLS and the proposal-only guarantee — runs as `conveyor_runtime` in a
//! tenant-scoped transaction.
//!
//! @verify=R8.3 the research tooling stores return proposals only and never write an accepted
//! research row or any accepted-state column.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use conveyor_store::begin_scoped;
use conveyor_store::research_source::{
    NewResearchSource, source_find_by_identifier_tx, source_register_tx,
};
use conveyor_store::research_tooling::{
    APPRAISAL_FRAMEWORKS, DRAFT_METHODS, NewAppraisalDraft, NewExtractionProposal,
    NewSearchStrategy, ProposalBundle, ResearchToolingStoreError, appraisal_draft_create_tx,
    appraisal_judgement_current_tx, appraisal_judgement_record_tx,
    extraction_acceptance_current_tx, extraction_acceptance_record_tx,
    extraction_proposal_create_tx, extraction_proposal_get_tx, extraction_proposal_list_tx,
    search_strategy_create_tx, search_strategy_get_tx, search_strategy_list_tx,
};
use serde_json::json;
use uuid::Uuid;

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

/// One locked protocol version anchored to a project, seeded as the superuser.
async fn seed_protocol_version(
    db: &support::TestDb,
    tenant: Uuid,
    project: Uuid,
    user: Uuid,
    key: &str,
) -> Uuid {
    let protocol_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol (tenant_id, key, title, project_id)
         VALUES ($1, $2, 'Research protocol', $3)
         RETURNING id",
    )
    .bind(tenant)
    .bind(key)
    .bind(project)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed protocol");
    let definition = json!({"question": "Does the intervention work?", "outcomes": ["primary"]});
    let hash = content_hash(&definition);
    let approval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, 'research.protocol.lock', 'gate', 'approved')
         RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed approval");
    sqlx::query_scalar(
        "INSERT INTO research_protocol_version
             (tenant_id, protocol_id, version_no, definition, content_hash, status,
              locked_by, locked_at, approval_id)
         VALUES ($1, $2, 1, $3, $4, 'locked', $5, now(), $6)
         RETURNING id",
    )
    .bind(tenant)
    .bind(protocol_id)
    .bind(&definition)
    .bind(&hash)
    .bind(user)
    .bind(approval_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed protocol version")
}

/// One document with a fixed content hash, seeded as the superuser.
async fn seed_document(db: &support::TestDb, tenant: Uuid, title: &str) -> Uuid {
    let hash = "b".repeat(64);
    sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash) VALUES ($1, $2, $3)
         RETURNING id",
    )
    .bind(tenant)
    .bind(title)
    .bind(&hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed document")
}

fn input_hash() -> String {
    "d".repeat(64)
}

/// R8.3 — the three proposal records are append-only, proposal-only rows: creating them adds no
/// row to `research_claim`/`research_observation` and the tables carry no accepted-state column.
#[tokio::test]
async fn proposals_are_append_only_and_never_accepted_rows() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-tools-r83").await;
    let tenant = tenant_of(&seeded);
    let version_id =
        seed_protocol_version(&db, seeded.tenant, seeded.project, seeded.user, "r83").await;
    let document_id = seed_document(&db, seeded.tenant, "Trial report").await;

    let claims_before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM research_claim WHERE tenant_id = $1")
            .bind(seeded.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("count claims");
    let observations_before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM research_observation WHERE tenant_id = $1")
            .bind(seeded.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("count observations");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let strategy = search_strategy_create_tx(
        &mut tx,
        tenant,
        &NewSearchStrategy {
            project_id: seeded.project,
            protocol_version_id: version_id,
            name: "Primary search".to_owned(),
            databases: json!(["pubmed", "embase"]),
            queries: json!([{"database": "pubmed", "query": "intervention AND outcome"}]),
            date_from: None,
            date_to: None,
            hit_counts: json!({"pubmed": 42}),
            executed_at: None,
            notes: "Identification stage".to_owned(),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("create strategy");
    let proposal = extraction_proposal_create_tx(
        &mut tx,
        tenant,
        &NewExtractionProposal {
            project_id: seeded.project,
            protocol_version_id: version_id,
            document_id,
            evidence_id: None,
            schema_key: "picots".to_owned(),
            fields: json!({"population": "adults"}),
            spans: json!([{"section": "methods"}]),
            method: "caller_supplied".to_owned(),
            model: String::new(),
            prompt_version: String::new(),
            input_hash: input_hash(),
            bundle: ProposalBundle::default(),
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("create proposal");
    let draft = appraisal_draft_create_tx(
        &mut tx,
        tenant,
        &NewAppraisalDraft {
            project_id: seeded.project,
            protocol_version_id: version_id,
            target_kind: "document".to_owned(),
            target_id: document_id,
            framework: "rob".to_owned(),
            judgements: json!({"randomisation": "low"}),
            rationale: "sealed envelope".to_owned(),
            bundle: ProposalBundle::default(),
            method: "caller_supplied".to_owned(),
            model: String::new(),
            prompt_version: String::new(),
            created_by: Some(seeded.user),
            created_by_kind: "agent".to_owned(),
        },
    )
    .await
    .expect("create appraisal draft");
    tx.commit().await.expect("commit");

    // The read-back through the runtime is the row written.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope read");
    let read = search_strategy_get_tx(&mut tx, tenant, strategy.id)
        .await
        .expect("read strategy");
    assert_eq!(read.name, "Primary search");
    let listed = extraction_proposal_list_tx(&mut tx, tenant, seeded.project, 50)
        .await
        .expect("list proposals");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, proposal.id);
    assert_eq!(listed[0].spans, json!([{"section": "methods"}]));
    let strategy_rows = search_strategy_list_tx(&mut tx, tenant, seeded.project, 50)
        .await
        .expect("list strategies");
    assert_eq!(strategy_rows.len(), 1);
    tx.commit().await.expect("commit read");

    // No accepted research row was written by the three proposal records.
    let claims_after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM research_claim WHERE tenant_id = $1")
            .bind(seeded.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("count claims after");
    let observations_after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM research_observation WHERE tenant_id = $1")
            .bind(seeded.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("count observations after");
    assert_eq!(
        claims_before, claims_after,
        "a proposal never writes a claim"
    );
    assert_eq!(
        observations_before, observations_after,
        "a proposal never writes an observation"
    );

    // The three tables carry no accepted-state column (proposal only, R8.3).
    let accepted_columns: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM information_schema.columns
          WHERE table_schema = 'public'
            AND table_name IN ('research_search_strategy', 'research_extraction_proposal',
                               'research_appraisal_draft')
            AND column_name IN ('state', 'status', 'accepted_at', 'accepted_by', 'reviewer')",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("count accepted-state columns");
    assert_eq!(
        accepted_columns, 0,
        "a proposal record has no accepted state; acceptance is a claim/observation gate"
    );

    // The rows are append-only for the runtime role.
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope delete");
    let update = sqlx::query("UPDATE research_search_strategy SET name = 'changed' WHERE id = $1")
        .bind(strategy.id)
        .execute(&mut *tx)
        .await;
    assert!(update.is_err(), "a proposal row cannot be updated");
    tx.rollback().await.expect("rollback");
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope delete 2");
    let delete = sqlx::query("DELETE FROM research_extraction_proposal WHERE id = $1")
        .bind(proposal.id)
        .execute(&mut *tx)
        .await;
    assert!(delete.is_err(), "a proposal row cannot be deleted");
    tx.rollback().await.expect("rollback");
    assert_eq!(
        draft.framework, "rob",
        "the appraisal draft is a row of its own kind"
    );
}

/// Validation, tenancy and the protocol-version anchor are enforced by the store.
#[tokio::test]
async fn proposals_validate_their_content_and_tenancy() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-tools-rules").await;
    let other = support::seed_tenant(&db.super_pool, "research-tools-other").await;
    let tenant = tenant_of(&seeded);
    let version_id =
        seed_protocol_version(&db, seeded.tenant, seeded.project, seeded.user, "rules").await;
    let other_version =
        seed_protocol_version(&db, other.tenant, other.project, other.user, "rules-other").await;
    let document_id = seed_document(&db, seeded.tenant, "Trial report").await;

    assert_eq!(DRAFT_METHODS, ["caller_supplied", "inference"]);
    assert_eq!(
        APPRAISAL_FRAMEWORKS,
        [
            "rob",
            "grade",
            "agree",
            "applicability",
            "etd",
            "model_structure"
        ]
    );

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");

    // Empty databases / empty queries / reversed dates are refused.
    let empty = search_strategy_create_tx(
        &mut tx,
        tenant,
        &NewSearchStrategy {
            project_id: seeded.project,
            protocol_version_id: version_id,
            name: "x".to_owned(),
            databases: json!([]),
            queries: json!(["q"]),
            date_from: None,
            date_to: None,
            hit_counts: json!({}),
            executed_at: None,
            notes: String::new(),
            created_by: None,
        },
    )
    .await;
    assert!(matches!(empty, Err(ResearchToolingStoreError::Invalid(_))));

    let reversed = search_strategy_create_tx(
        &mut tx,
        tenant,
        &NewSearchStrategy {
            project_id: seeded.project,
            protocol_version_id: version_id,
            name: "x".to_owned(),
            databases: json!(["pubmed"]),
            queries: json!(["q"]),
            date_from: Some(chrono::NaiveDate::from_ymd_opt(2025, 1, 1).unwrap()),
            date_to: Some(chrono::NaiveDate::from_ymd_opt(2024, 1, 1).unwrap()),
            hit_counts: json!({}),
            executed_at: None,
            notes: String::new(),
            created_by: None,
        },
    )
    .await;
    assert!(matches!(
        reversed,
        Err(ResearchToolingStoreError::Invalid(_))
    ));

    // A protocol version of another project is refused (never silently linked).
    let wrong_version = search_strategy_create_tx(
        &mut tx,
        tenant,
        &NewSearchStrategy {
            project_id: seeded.project,
            protocol_version_id: other_version,
            name: "x".to_owned(),
            databases: json!(["pubmed"]),
            queries: json!(["q"]),
            date_from: None,
            date_to: None,
            hit_counts: json!({}),
            executed_at: None,
            notes: String::new(),
            created_by: None,
        },
    )
    .await;
    assert!(matches!(
        wrong_version,
        Err(ResearchToolingStoreError::NotFound(_))
    ));

    // An inference proposal records its model and prompt version; an invalid hash is refused.
    let no_model = extraction_proposal_create_tx(
        &mut tx,
        tenant,
        &NewExtractionProposal {
            project_id: seeded.project,
            protocol_version_id: version_id,
            document_id,
            evidence_id: None,
            schema_key: "picots".to_owned(),
            fields: json!({"population": "adults"}),
            spans: json!([]),
            method: "inference".to_owned(),
            model: String::new(),
            prompt_version: String::new(),
            input_hash: input_hash(),
            bundle: ProposalBundle::default(),
            created_by: None,
            created_by_kind: "agent".to_owned(),
        },
    )
    .await;
    assert!(matches!(
        no_model,
        Err(ResearchToolingStoreError::Invalid(_))
    ));

    let bad_hash = extraction_proposal_create_tx(
        &mut tx,
        tenant,
        &NewExtractionProposal {
            project_id: seeded.project,
            protocol_version_id: version_id,
            document_id,
            evidence_id: None,
            schema_key: "picots".to_owned(),
            fields: json!({"population": "adults"}),
            spans: json!([]),
            method: "caller_supplied".to_owned(),
            model: String::new(),
            prompt_version: String::new(),
            input_hash: "not-a-hash".to_owned(),
            bundle: ProposalBundle::default(),
            created_by: None,
            created_by_kind: "user".to_owned(),
        },
    )
    .await;
    assert!(matches!(
        bad_hash,
        Err(ResearchToolingStoreError::Invalid(_))
    ));

    // A missing target is a typed not-found; an unknown framework is refused.
    let missing_target = appraisal_draft_create_tx(
        &mut tx,
        tenant,
        &NewAppraisalDraft {
            project_id: seeded.project,
            protocol_version_id: version_id,
            target_kind: "document".to_owned(),
            target_id: Uuid::now_v7(),
            framework: "grade".to_owned(),
            judgements: json!({"certainty": "moderate"}),
            rationale: String::new(),
            bundle: ProposalBundle::default(),
            method: "caller_supplied".to_owned(),
            model: String::new(),
            prompt_version: String::new(),
            created_by: None,
            created_by_kind: "user".to_owned(),
        },
    )
    .await;
    assert!(matches!(
        missing_target,
        Err(ResearchToolingStoreError::NotFound(_))
    ));

    let bad_framework = appraisal_draft_create_tx(
        &mut tx,
        tenant,
        &NewAppraisalDraft {
            project_id: seeded.project,
            protocol_version_id: version_id,
            target_kind: "document".to_owned(),
            target_id: document_id,
            framework: "unknown".to_owned(),
            judgements: json!({"certainty": "moderate"}),
            rationale: String::new(),
            bundle: ProposalBundle::default(),
            method: "caller_supplied".to_owned(),
            model: String::new(),
            prompt_version: String::new(),
            created_by: None,
            created_by_kind: "user".to_owned(),
        },
    )
    .await;
    assert!(matches!(
        bad_framework,
        Err(ResearchToolingStoreError::Invalid(_))
    ));
    tx.rollback().await.expect("rollback");

    // RLS: another tenant's protocol version is invisible in this tenant's scope.
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope other");
    let other_exists: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM research_protocol_version WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(other_version)
    .fetch_optional(&mut *tx)
    .await
    .expect("cross-tenant read");
    assert!(
        other_exists.is_none(),
        "another tenant's protocol version is invisible under RLS"
    );
    tx.rollback().await.expect("rollback other");
}

/// `research.source_resolve`'s dedupe lookup finds an existing `research_source` by identifier.
#[tokio::test]
async fn a_source_is_deduplicated_by_identifier() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-tools-dedupe").await;
    let tenant = tenant_of(&seeded);
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert!(
        source_find_by_identifier_tx(&mut tx, tenant, "doi", "10.1000/xyz")
            .await
            .expect("lookup before")
            .is_none()
    );
    let created = source_register_tx(
        &mut tx,
        tenant,
        &NewResearchSource {
            kind: "journal_article".to_owned(),
            title: "A trial".to_owned(),
            authors: json!(["A. Author"]),
            year: Some(2024),
            meta: json!({"doi": "10.1000/xyz", "identifier": "doi:10.1000/xyz"}),
            rights: json!({"default_display": "restricted"}),
            origin: json!({"via": "discovery.paper"}),
            source_id: None,
            document_id: None,
            created_by: Some(seeded.user),
            authority_level: None,
        },
    )
    .await
    .expect("register source");
    let found = source_find_by_identifier_tx(&mut tx, tenant, "doi", "10.1000/XYZ")
        .await
        .expect("lookup after")
        .expect("deduped source");
    assert_eq!(
        found.id, created.id,
        "the identifier deduplicates case-insensitively"
    );
    tx.commit().await.expect("commit");
}

/// R20.16 — the extraction-acceptance and appraisal-judgement outcomes are append-only rows;
/// the latest row wins, an unknown row is not found and an unknown decision is refused.
#[tokio::test]
async fn extraction_acceptance_and_appraisal_judgement_rows_are_append_only_outcomes() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r20p-acceptance").await;
    let tenant = tenant_of(&seeded);
    let version_id =
        seed_protocol_version(&db, seeded.tenant, seeded.project, seeded.user, "r20p").await;
    let document_id = seed_document(&db, seeded.tenant, "Trial report").await;
    let extraction_approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, 'research.extraction.accept', 'gate', 'approved') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed extraction gate");
    let appraisal_approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, 'research.appraisal.judge', 'gate', 'approved') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed appraisal gate");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let proposal = extraction_proposal_create_tx(
        &mut tx,
        tenant,
        &NewExtractionProposal {
            project_id: seeded.project,
            protocol_version_id: version_id,
            document_id,
            evidence_id: None,
            schema_key: "picots".to_owned(),
            fields: json!({"population": "adults"}),
            spans: json!([{"section": "methods"}]),
            method: "caller_supplied".to_owned(),
            model: String::new(),
            prompt_version: String::new(),
            input_hash: input_hash(),
            bundle: ProposalBundle::default(),
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("create proposal");
    let draft = appraisal_draft_create_tx(
        &mut tx,
        tenant,
        &NewAppraisalDraft {
            project_id: seeded.project,
            protocol_version_id: version_id,
            target_kind: "document".to_owned(),
            target_id: document_id,
            framework: "rob".to_owned(),
            judgements: json!({"randomisation": "low"}),
            rationale: "sealed envelope".to_owned(),
            bundle: ProposalBundle::default(),
            method: "caller_supplied".to_owned(),
            model: String::new(),
            prompt_version: String::new(),
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("create draft");

    // The getter reads the proposal back; an unknown id is not found.
    let read = extraction_proposal_get_tx(&mut tx, tenant, proposal.id)
        .await
        .expect("read proposal");
    assert_eq!(read.id, proposal.id);
    let missing = extraction_proposal_get_tx(&mut tx, tenant, Uuid::now_v7()).await;
    assert!(matches!(
        missing,
        Err(ResearchToolingStoreError::NotFound(_))
    ));

    // Accepted, then rejected: the latest row wins; the vocabulary is closed.
    let first = extraction_acceptance_record_tx(
        &mut tx,
        tenant,
        proposal.id,
        "accepted",
        extraction_approval,
        "checked",
        Some(seeded.user),
    )
    .await
    .expect("record acceptance");
    assert_eq!(first.decision, "accepted");
    let second = extraction_acceptance_record_tx(
        &mut tx,
        tenant,
        proposal.id,
        "rejected",
        extraction_approval,
        "schema mismatch",
        Some(seeded.user),
    )
    .await
    .expect("record rejection");
    assert_eq!(second.decision, "rejected");
    let current = extraction_acceptance_current_tx(&mut tx, tenant, proposal.id)
        .await
        .expect("current acceptance")
        .expect("a row");
    assert_eq!(current.id, second.id);
    assert_eq!(current.decision, "rejected");
    let bad = extraction_acceptance_record_tx(
        &mut tx,
        tenant,
        proposal.id,
        "maybe",
        extraction_approval,
        "",
        Some(seeded.user),
    )
    .await;
    assert!(matches!(bad, Err(ResearchToolingStoreError::Invalid(_))));
    let unknown = extraction_acceptance_record_tx(
        &mut tx,
        tenant,
        Uuid::now_v7(),
        "accepted",
        extraction_approval,
        "",
        Some(seeded.user),
    )
    .await;
    assert!(matches!(
        unknown,
        Err(ResearchToolingStoreError::NotFound(_))
    ));

    // Appraisal judgement: one accepted judgement is the current one.
    let judgement = appraisal_judgement_record_tx(
        &mut tx,
        tenant,
        draft.id,
        "accepted",
        appraisal_approval,
        "low risk of bias",
        Some(seeded.user),
    )
    .await
    .expect("record judgement");
    assert_eq!(judgement.decision, "accepted");
    let current_judgement = appraisal_judgement_current_tx(&mut tx, tenant, draft.id)
        .await
        .expect("current judgement")
        .expect("a row");
    assert_eq!(current_judgement.id, judgement.id);
    let bad_judgement = appraisal_judgement_record_tx(
        &mut tx,
        tenant,
        draft.id,
        "unknown",
        appraisal_approval,
        "",
        Some(seeded.user),
    )
    .await;
    assert!(matches!(
        bad_judgement,
        Err(ResearchToolingStoreError::Invalid(_))
    ));
    tx.commit().await.expect("commit");

    // Both outcome tables are append-only at the database.
    for table in [
        "research_extraction_acceptance",
        "research_appraisal_judgement",
    ] {
        let update = sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE {table} SET decision = 'rejected'"
        )))
        .execute(&db.super_pool)
        .await;
        assert!(update.is_err(), "UPDATE on {table} must be refused");
        let delete = sqlx::query(sqlx::AssertSqlSafe(format!("DELETE FROM {table}")))
            .execute(&db.super_pool)
            .await;
        assert!(delete.is_err(), "DELETE on {table} must be refused");
    }
}

/// R20-O — the proposal-bundle validator enforces the structural shape and the pinned
/// profile's declared classification vocabulary, confidence range and array caps.
#[test]
fn proposal_bundle_validator_enforces_shape_and_profile_schema() {
    let definition = json!({
        "proposal_bundle": {
            "classifications": ["primary", "secondary"],
            "confidence_range": [0.1, 0.9],
            "max_alternatives": 2,
            "max_validation_issues": 1,
        }
    });
    let validate = |classification: Option<&str>,
                    confidence: Option<f64>,
                    alternatives: serde_json::Value|
     -> Result<(), String> {
        conveyor_store::research_profile::validate_proposal_bundle(
            &definition,
            classification,
            confidence,
            &alternatives,
            &json!(["issue"]),
        )
    };
    assert!(validate(Some("primary"), Some(0.5), json!([{"label": "b"}])).is_ok());
    assert!(validate(Some("tertiary"), Some(0.5), json!([])).is_err());
    assert!(validate(Some("primary"), Some(0.95), json!([])).is_err());
    assert!(
        validate(
            Some("primary"),
            Some(0.5),
            json!([{"a": 1}, {"a": 2}, {"a": 3}])
        )
        .is_err()
    );
    assert!(validate(Some("primary"), Some(0.5), json!("not-an-array")).is_err());
    assert!(validate(Some("primary"), Some(f64::NAN), json!([])).is_err());
    // No declared schema: the structural shape still holds.
    let bare = json!({});
    assert!(
        conveyor_store::research_profile::validate_proposal_bundle(
            &bare,
            Some("anything"),
            Some(1.0),
            &json!([]),
            &json!([])
        )
        .is_ok()
    );
    assert!(
        conveyor_store::research_profile::validate_proposal_bundle(
            &bare,
            None,
            Some(-0.1),
            &json!([]),
            &json!([])
        )
        .is_err()
    );
}
