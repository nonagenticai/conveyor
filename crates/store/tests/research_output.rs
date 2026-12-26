//! R6 of the research capability (conveyor#3423): output compilation and publication.
//!
//! `cargo test -p conveyor-store --test integration research_output`.
//!
//! Fixtures run as the superuser (the positive control); the behaviour under test — the
//! content-addressed snapshot, the unresolved-claim refusal, the deterministic rendering, the
//! manifest artifact hash, the publication gate and the immutability rules — runs as
//! `conveyor_runtime` in a tenant-scoped transaction.
//!
//! @verify=R6.1 compiling from a snapshot with an unresolved claim refuses with the claim id.
//! @verify=R6.2 a published output's document hash equals the manifest's artifact hash.
//! @verify=R6.3 publication without a passing approval decision is refused.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use conveyor_store::begin_scoped;
use conveyor_store::document::{NewDocument, create_document_tx};
use conveyor_store::record::record_page::sha256_hex;
use conveyor_store::research_output::{
    NewCompiledOutput, NewResearchOutput, OutputDocumentRef, ResearchOutputStoreError,
    apply_output_publish_tx, build_artifact_tx, build_output_manifest,
    build_output_manifest_with_context, built_in_template, canonical_counts, canonical_counts_hash,
    compile_check_tx, create_publication_asset_tx, manifest_hash, mark_compiled_tx,
    missing_output_signoffs_tx, output_approvals_tx, output_evidence_rights_tx, output_get_tx,
    output_list_tx, output_manifest_context_tx, output_supersede_tx, output_withdraw_tx,
    prepare_tx, publish_check_tx, render_csv, render_html, render_json, template_for_output_tx,
    verify_output_tx,
};
use conveyor_store::research_profile::{
    NewResearchProfile, NewResearchProfilePin, NewResearchProfileVersion, profile_activate_tx,
    profile_create_tx, profile_pin_tx, profile_version_create_tx,
};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

/// One approved approval row on one gate, seeded as the superuser.
async fn seed_approval(db: &support::TestDb, tenant: Uuid, gate: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, $2, 'gate', 'approved')
         RETURNING id",
    )
    .bind(tenant)
    .bind(gate)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed approval")
}

/// One pending approval row on one gate, seeded as the superuser.
async fn seed_pending_approval(db: &support::TestDb, tenant: Uuid, gate: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, $2, 'gate', 'pending')
         RETURNING id",
    )
    .bind(tenant)
    .bind(gate)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed pending approval")
}

/// One approved publication approval row with a chosen quorum, seeded as the superuser.
async fn seed_publication_approval(
    db: &support::TestDb,
    tenant: Uuid,
    target: &str,
    required_decisions: i32,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, 'research.output.publish', 'publication', 'approved', $2,
                 jsonb_build_object('target', $3))
         RETURNING id",
    )
    .bind(tenant)
    .bind(required_decisions)
    .bind(target)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed publication approval")
}

/// One locked protocol version anchored to a project, seeded as the superuser.
async fn seed_protocol_version(
    db: &support::TestDb,
    tenant: Uuid,
    project: Uuid,
    user: Uuid,
    key: &str,
) -> (Uuid, Uuid, String) {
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
    let approval_id = seed_approval(db, tenant, "research.protocol.lock").await;
    let version_id: Uuid = sqlx::query_scalar(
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
    .expect("seed protocol version");
    (protocol_id, version_id, hash)
}

/// One claim row in a chosen state, seeded as the superuser.
async fn seed_claim(
    db: &support::TestDb,
    tenant: Uuid,
    protocol_version_id: Uuid,
    user: Uuid,
    state: &str,
    statement: &str,
) -> (Uuid, String) {
    let hash = content_hash(&json!({"statement": statement}));
    let approval_id = seed_approval(db, tenant, "research.claim.accept").await;
    let id: Uuid = if state == "accepted" {
        sqlx::query_scalar(
            "INSERT INTO research_claim
                 (tenant_id, protocol_version_id, kind, statement, assertion_basis, content_hash,
                  state, accepted_by, accepted_at, approval_id)
             VALUES ($1, $2, 'finding', $3, 'evidence', $4, 'accepted', $5, now(), $6)
             RETURNING id",
        )
        .bind(tenant)
        .bind(protocol_version_id)
        .bind(statement)
        .bind(&hash)
        .bind(user)
        .bind(approval_id)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed accepted claim")
    } else {
        sqlx::query_scalar(
            "INSERT INTO research_claim
                 (tenant_id, protocol_version_id, kind, statement, assertion_basis, content_hash,
                  state)
             VALUES ($1, $2, 'finding', $3, 'evidence', $4, $5)
             RETURNING id",
        )
        .bind(tenant)
        .bind(protocol_version_id)
        .bind(statement)
        .bind(&hash)
        .bind(state)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed claim")
    };
    (id, hash)
}

/// Move a proposed claim to accepted with a fresh accepted-gate approval (superuser). Evidence
/// links attach to a proposed claim only, so fixtures link first and accept afterwards.
async fn accept_claim(db: &support::TestDb, tenant: Uuid, claim_id: Uuid, user: Uuid) {
    let approval_id = seed_approval(db, tenant, "research.claim.accept").await;
    sqlx::query(
        "UPDATE research_claim
            SET state = 'accepted', accepted_by = $3, accepted_at = now(), approval_id = $4
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant)
    .bind(claim_id)
    .bind(user)
    .bind(approval_id)
    .execute(&db.super_pool)
    .await
    .expect("accept claim");
}

/// One evidence row on a document, then one observation in a chosen state (superuser).
async fn seed_observation(
    db: &support::TestDb,
    tenant: Uuid,
    protocol_version_id: Uuid,
    user: Uuid,
    state: &str,
    subject: &str,
) -> (Uuid, String) {
    let doc_hash = "ab".repeat(32);
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash) VALUES ($1, 'Trial report', $2)
         RETURNING id",
    )
    .bind(tenant)
    .bind(&doc_hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed document");
    let evidence_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence (tenant_id, document_id, locator, content_hash)
         VALUES ($1, $2, 'p. 12', $3)
         RETURNING id",
    )
    .bind(tenant)
    .bind(document_id)
    .bind(&doc_hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed evidence");
    let value = json!({"value": 0.25});
    let hash = content_hash(&json!({"subject": subject, "field": "effect", "value": value}));
    let approval_id = seed_approval(db, tenant, "research.observation.accept").await;
    let id: Uuid = if state == "accepted" {
        sqlx::query_scalar(
            "INSERT INTO research_observation
                 (tenant_id, protocol_version_id, evidence_id, subject, field, value, content_hash,
                  state, accepted_by, accepted_at, approval_id)
             VALUES ($1, $2, $3, $4, 'effect', $5, $6, 'accepted', $7, now(), $8)
             RETURNING id",
        )
        .bind(tenant)
        .bind(protocol_version_id)
        .bind(evidence_id)
        .bind(subject)
        .bind(&value)
        .bind(&hash)
        .bind(user)
        .bind(approval_id)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed accepted observation")
    } else {
        sqlx::query_scalar(
            "INSERT INTO research_observation
                 (tenant_id, protocol_version_id, evidence_id, subject, field, value, content_hash,
                  state)
             VALUES ($1, $2, $3, $4, 'effect', $5, $6, $7)
             RETURNING id",
        )
        .bind(tenant)
        .bind(protocol_version_id)
        .bind(evidence_id)
        .bind(subject)
        .bind(&value)
        .bind(&hash)
        .bind(state)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed observation")
    };
    (id, hash)
}

/// One analysis spec and run (with its hash-pinned result document), seeded as the superuser.
async fn seed_analysis_run(
    db: &support::TestDb,
    tenant: Uuid,
    project: Uuid,
    protocol_version_id: Uuid,
    result: Value,
) -> (Uuid, String, String) {
    let parameters =
        json!({"studies": [{"effect_size": 0.2, "standard_error": 0.1, "sample_size": 100}]});
    let tolerance = json!({"relative": 1e-9, "absolute": 1e-12});
    let spec_hash = content_hash(&json!({
        "protocol_version_id": protocol_version_id,
        "method": "meta_analysis",
        "use_mode": "publication",
        "estimand": "pooled effect",
        "parameters": parameters,
        "inputs": [],
        "tolerance": tolerance,
    }));
    let spec_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_analysis_spec
             (tenant_id, project_id, protocol_version_id, method, use_mode, estimand, parameters,
              inputs, tolerance, canonical_hash)
         VALUES ($1, $2, $3, 'meta_analysis', 'publication', 'pooled effect', $4, '[]'::jsonb, $5, $6)
         RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .bind(protocol_version_id)
    .bind(&parameters)
    .bind(&tolerance)
    .bind(&spec_hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed analysis spec");
    let body = serde_json::to_string(&result).expect("serialise result");
    let result_hash = sha256_hex(body.as_bytes());
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, kind, title, content_hash, body)
         VALUES ($1, $2, 'report', 'Research analysis result', $3, $4)
         RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .bind(&result_hash)
    .bind(&body)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed result document");
    let manifest = json!({
        "schema": "conveyor.research.analysis_manifest/1",
        "spec_hash": spec_hash,
        "method": "meta_analysis",
        "result_hash": result_hash,
    });
    let manifest_hash = content_hash(&manifest);
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_analysis_run
             (tenant_id, spec_id, executor_kind, engine, engine_version, use_mode, tolerances,
              result_document_id, result_hash, manifest, manifest_hash)
         VALUES ($1, $2, 'in_process', 'conveyor-scientific', '0.1.0', 'publication', $3, $4, $5, $6, $7)
         RETURNING id",
    )
    .bind(tenant)
    .bind(spec_id)
    .bind(&tolerance)
    .bind(document_id)
    .bind(&result_hash)
    .bind(&manifest)
    .bind(&manifest_hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed analysis run");
    // R20-C: a publication run compiles only after an accepted diagnostic decision.
    sqlx::query(
        "INSERT INTO research_diagnostic_decision (tenant_id, run_id, decision, note)
         VALUES ($1, $2, 'accepted', 'seeded accepted')",
    )
    .bind(tenant)
    .bind(run_id)
    .execute(&db.super_pool)
    .await
    .expect("seed accepted diagnostic decision");
    (run_id, manifest_hash, result_hash)
}

/// One compiled output driven through the store exactly as `research.output_compile` does.
async fn compile_output(
    tx: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    output_id: Uuid,
) -> conveyor_store::research_output::ResearchOutputRow {
    let row = compile_check_tx(&mut *tx, tenant, output_id)
        .await
        .expect("compile check");
    let template = template_for_output_tx(&mut *tx, tenant, &row)
        .await
        .expect("template");
    let artifact = build_artifact_tx(&mut *tx, tenant, &row)
        .await
        .expect("artifact");
    let json_body = render_json(&artifact);
    let html_body = render_html(&artifact, &template);
    let csv_body = render_csv(&artifact, &template);
    let json_hash = sha256_hex(json_body.as_bytes());
    let html_hash = sha256_hex(html_body.as_bytes());
    let csv_hash = sha256_hex(csv_body.as_bytes());
    let json_id = Uuid::now_v7();
    let html_id = Uuid::now_v7();
    let csv_id = Uuid::now_v7();
    let documents = json!({
        "json": {"document_id": json_id, "content_hash": json_hash},
        "html": {"document_id": html_id, "content_hash": html_hash},
        "csv": {"document_id": csv_id, "content_hash": csv_hash},
    });
    for (format, document_id, body, hash) in [
        ("json", json_id, json_body, json_hash.clone()),
        ("html", html_id, html_body, html_hash.clone()),
        ("csv", csv_id, csv_body, csv_hash.clone()),
    ] {
        create_document_tx(
            &mut *tx,
            tenant,
            &NewDocument {
                id: document_id,
                project_id: Some(project_id),
                card_id: None,
                parent_document_id: None,
                kind: "report".to_owned(),
                title: format!("Research output {output_id} — {format}"),
                status: "active".to_owned(),
                object_key: None,
                content_hash: Some(hash.clone()),
                body: Some(body),
                external_ref: None,
                meta: json!({"output_id": output_id, "format": format}),
                publishable: false,
                category: Some("research_output".to_owned()),
                unit: None,
                created_by: None,
                updated_by: None,
            },
        )
        .await
        .expect("store compiled document");
    }
    let approvals = output_approvals_tx(&mut *tx, tenant, &row)
        .await
        .expect("approvals");
    let manifest = build_output_manifest(&row, &documents, &json_hash, &approvals);
    let manifest_hash = manifest_hash(&manifest);
    let governed_asset_id = create_publication_asset_tx(
        &mut *tx,
        tenant,
        &row,
        &json_hash,
        &format!("Research output {output_id}"),
        None,
    )
    .await
    .expect("create publication asset");
    mark_compiled_tx(
        &mut *tx,
        tenant,
        output_id,
        &NewCompiledOutput {
            documents,
            artifact_hash: json_hash,
            manifest,
            manifest_hash,
            governed_asset_id,
        },
    )
    .await
    .expect("record compiled output")
}

/// R6.1 — compiling from a snapshot with an unresolved claim refuses with the claim id.
#[tokio::test]
async fn compile_refuses_an_unresolved_claim_naming_its_id() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-output-r61").await;
    let tenant = tenant_of(&seeded);
    let (_protocol_id, version_id, _hash) =
        seed_protocol_version(&db, seeded.tenant, seeded.project, seeded.user, "r61").await;
    let (accepted_id, _) = seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "accepted",
        "The intervention reduced blood pressure.",
    )
    .await;
    let (proposed_id, _) = seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "proposed",
        "A pending hypothesis.",
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let base = NewResearchOutput {
        protocol_version_id: version_id,
        corpus_version_id: None,
        claim_ids: None,
        observation_ids: None,
        analysis_run_ids: None,
        template_name: None,
        created_by: Some(seeded.user),
        created_by_kind: "user".to_owned(),
    };

    // Naming a proposed claim at prepare is refused with its id.
    let refused = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            claim_ids: Some(vec![proposed_id]),
            ..base.clone()
        },
    )
    .await;
    match refused {
        Err(ResearchOutputStoreError::UnresolvedClaim { claim_id, state }) => {
            assert_eq!(claim_id, proposed_id);
            assert_eq!(state, "proposed");
        }
        other => panic!("a proposed claim must be refused naming its id: {other:?}"),
    }

    // The default snapshot takes only the accepted claim.
    let (row, created) = prepare_tx(&mut tx, tenant, &base).await.expect("prepare");
    assert!(created);
    assert_eq!(row.claim_ids, vec![accepted_id]);

    // An identical snapshot resolves to the same row.
    let (again, created_again) = prepare_tx(&mut tx, tenant, &base)
        .await
        .expect("prepare again");
    assert!(!created_again);
    assert_eq!(again.id, row.id);
    assert_eq!(again.snapshot_hash, row.snapshot_hash);

    // Once the snapshotted claim leaves `accepted`, compile refuses naming the claim id.
    sqlx::query(
        "UPDATE research_claim SET state = 'superseded', superseded_at = now(),
                superseded_by = id, supersede_approval_id = approval_id
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(accepted_id)
    .execute(&db.super_pool)
    .await
    .expect("supersede the claim as superuser");
    tx.commit().await.expect("commit");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope 2");
    let refused_compile = compile_check_tx(&mut tx, tenant, row.id).await;
    match refused_compile {
        Err(ResearchOutputStoreError::UnresolvedClaim { claim_id, state }) => {
            assert_eq!(claim_id, accepted_id);
            assert_eq!(state, "superseded");
        }
        other => panic!("compile must refuse the superseded claim with its id: {other:?}"),
    }
}

/// R6.2 — a published output's document hash equals the manifest's artifact hash; identical
/// snapshot and template render identical bytes.
#[tokio::test]
async fn published_document_hash_equals_the_manifest_artifact_hash() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-output-r62").await;
    let tenant = tenant_of(&seeded);
    let (_protocol_id, version_id, _hash) =
        seed_protocol_version(&db, seeded.tenant, seeded.project, seeded.user, "r62").await;
    let (claim_id, _) = seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "accepted",
        "The intervention reduced blood pressure.",
    )
    .await;
    let (observation_id, _) = seed_observation(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "accepted",
        "intervention:telemonitoring",
    )
    .await;
    let result = json!({"pooled_effect": 0.2, "pooled_se": 0.078});
    let (run_id, _manifest_hash, result_hash) = seed_analysis_run(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        result.clone(),
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (row, _) = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            protocol_version_id: version_id,
            corpus_version_id: None,
            claim_ids: None,
            observation_ids: None,
            analysis_run_ids: None,
            template_name: None,
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("prepare");
    assert_eq!(row.claim_ids, vec![claim_id]);
    assert_eq!(row.observation_ids, vec![observation_id]);
    assert_eq!(row.analysis_run_ids, vec![run_id]);

    // Rendering is deterministic: two renders of the same artifact are byte-identical.
    let template = template_for_output_tx(&mut tx, tenant, &row)
        .await
        .expect("template");
    assert_eq!(template, built_in_template());
    let artifact = build_artifact_tx(&mut tx, tenant, &row)
        .await
        .expect("artifact");
    // The producer's stored result numbers are copied verbatim, never recomputed.
    assert_eq!(artifact["analysis_runs"][0]["result"], result);
    assert_eq!(artifact["analysis_runs"][0]["result_hash"], result_hash);
    let json_a = render_json(&artifact);
    let json_b = render_json(&artifact);
    assert_eq!(json_a, json_b);
    assert_eq!(
        render_html(&artifact, &template),
        render_html(&artifact, &template)
    );
    assert_eq!(
        render_csv(&artifact, &template),
        render_csv(&artifact, &template)
    );
    assert!(
        json_a.contains(&result_hash),
        "the result hash renders in the artifact"
    );

    let compiled = compile_output(&mut tx, tenant, seeded.project, row.id).await;
    assert_eq!(compiled.status, "compiled");
    let manifest = compiled.manifest.clone();
    let artifact_hash = compiled.artifact_hash.clone().expect("artifact hash");
    // R6.2 core: the manifest's artifact hash IS the JSON document's content hash.
    assert_eq!(manifest["artifact_hash"], json!(artifact_hash));
    assert_eq!(
        manifest["documents"]["json"],
        json!(compiled.documents["json"]["content_hash"])
    );
    let json_document_id = compiled.documents["json"]["document_id"]
        .as_str()
        .and_then(|text| Uuid::parse_str(text).ok())
        .expect("json document id");
    let body: String =
        sqlx::query_scalar("SELECT body FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant)
            .bind(json_document_id)
            .fetch_one(&mut *tx)
            .await
            .expect("read compiled document");
    assert_eq!(sha256_hex(body.as_bytes()), artifact_hash);

    // Publication flips the output and its governed publication asset together.
    let approval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, 'research.output.publish', 'publication', 'approved',
                 jsonb_build_object('target', 'research_output/' || $2::text))
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(row.id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed approved publication gate");
    tx.commit().await.expect("commit");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope 2");
    let published =
        apply_output_publish_tx(&mut tx, tenant, row.id, approval_id, Some(seeded.user))
            .await
            .expect("publish");
    assert_eq!(published.status, "published");
    assert_eq!(
        published.artifact_hash.as_deref(),
        Some(artifact_hash.as_str())
    );
    assert_eq!(published.manifest["artifact_hash"], json!(artifact_hash));
    let asset_status: String =
        sqlx::query_scalar("SELECT status FROM governed_asset WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant)
            .bind(published.governed_asset_id.expect("asset id"))
            .fetch_one(&mut *tx)
            .await
            .expect("read governed asset");
    assert_eq!(asset_status, "approved");
}

/// R6.3 — publication without a passing approval decision is refused.
#[tokio::test]
async fn publication_without_a_passing_approval_is_refused() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-output-r63").await;
    let tenant = tenant_of(&seeded);
    let (_protocol_id, version_id, _hash) =
        seed_protocol_version(&db, seeded.tenant, seeded.project, seeded.user, "r63").await;
    seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "accepted",
        "Supported claim.",
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (row, _) = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            protocol_version_id: version_id,
            corpus_version_id: None,
            claim_ids: None,
            observation_ids: None,
            analysis_run_ids: None,
            template_name: None,
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("prepare");

    // A prepared output carries no publication gate yet.
    let not_compiled = publish_check_tx(&mut tx, tenant, row.id).await;
    assert!(matches!(
        not_compiled,
        Err(ResearchOutputStoreError::NotCompiled(_))
    ));
    let pending_approval =
        seed_pending_approval(&db, seeded.tenant, "research.output.publish").await;
    let refused_published =
        apply_output_publish_tx(&mut tx, tenant, row.id, pending_approval, Some(seeded.user)).await;
    assert!(
        matches!(
            refused_published,
            Err(ResearchOutputStoreError::NotCompiled(_))
                | Err(ResearchOutputStoreError::ApprovalNotPassed)
        ),
        "an uncompiled output cannot be published: {refused_published:?}"
    );

    compile_output(&mut tx, tenant, seeded.project, row.id).await;
    let check = publish_check_tx(&mut tx, tenant, row.id)
        .await
        .expect("publish check on compiled output");
    assert!(!check.dual_control, "an unpinned project is single-control");

    // A pending approval is not a passing approval.
    let pending_approval =
        seed_pending_approval(&db, seeded.tenant, "research.output.publish").await;
    let refused =
        apply_output_publish_tx(&mut tx, tenant, row.id, pending_approval, Some(seeded.user)).await;
    assert!(
        matches!(refused, Err(ResearchOutputStoreError::ApprovalNotPassed)),
        "a pending gate must not publish: {refused:?}"
    );
    // An approved gate of another kind is not a passing publication approval.
    let wrong_gate = seed_approval(&db, seeded.tenant, "research.claim.accept").await;
    let refused =
        apply_output_publish_tx(&mut tx, tenant, row.id, wrong_gate, Some(seeded.user)).await;
    assert!(matches!(
        refused,
        Err(ResearchOutputStoreError::ApprovalNotPassed)
    ));
    // The row is still compiled, not published.
    let after = output_get_tx(&mut tx, tenant, row.id)
        .await
        .expect("read")
        .expect("row");
    assert_eq!(after.status, "compiled");

    // A direct status flip without the publication approval fields is refused by the CHECK.
    // The refused statement aborts its transaction, so it runs in its own scope.
    let mut probe = begin_scoped(&db.runtime, tenant).await.expect("scope flip");
    let flip: Result<Uuid, sqlx::Error> = sqlx::query_scalar(
        "UPDATE research_output SET status = 'published' WHERE tenant_id = $1 AND id = $2
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(row.id)
    .fetch_one(&mut *probe)
    .await;
    assert!(
        flip.is_err(),
        "a published row needs its approval and stamp"
    );
    probe.rollback().await.expect("rollback flip");

    // An approved publication gate publishes.
    let approved: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, 'research.output.publish', 'publication', 'approved',
                 jsonb_build_object('target', 'research_output/' || $2::text))
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(row.id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed approved gate");
    let published = apply_output_publish_tx(&mut tx, tenant, row.id, approved, Some(seeded.user))
        .await
        .expect("publish with the approved gate");
    assert_eq!(published.status, "published");
}

/// Dual control, templates, snapshot validation, RLS and immutability.
#[tokio::test]
async fn dual_control_template_override_rls_and_immutability() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-output-rules").await;
    let tenant = tenant_of(&seeded);
    let other = support::seed_tenant(&db.super_pool, "research-output-other").await;
    let other_tenant = tenant_of(&other);
    let (_protocol_id, version_id, _hash) =
        seed_protocol_version(&db, seeded.tenant, seeded.project, seeded.user, "rules").await;
    seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "accepted",
        "Supported claim.",
    )
    .await;

    // Pin a profile declaring dual control and a named template.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let profile = profile_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfile {
            key: "ahtapol-hta".to_owned(),
            name: "HTA profile".to_owned(),
            description: String::new(),
            meta: json!({}),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("profile");
    let definition = json!({
        "interpretation_ceiling": "machine_proposed",
        "publication": {"dual_control": true},
        "templates": {
            "brief": {
                "title": "HTA brief",
                "locale": "pl",
                "headings": {"claims": "Findings"}
            }
        }
    });
    let version = profile_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfileVersion {
            profile_id: profile.id,
            definition,
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("profile version");
    let active = profile_activate_tx(&mut tx, tenant, version.id, Some(seeded.user))
        .await
        .expect("activate");
    profile_pin_tx(
        &mut tx,
        tenant,
        &NewResearchProfilePin {
            project_id: seeded.project,
            profile_version_id: active.id,
            pinned_by: Some(seeded.user),
        },
    )
    .await
    .expect("pin");

    // A named template comes from the pinned profile version; an unknown one is refused.
    let (row, _) = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            protocol_version_id: version_id,
            corpus_version_id: None,
            claim_ids: None,
            observation_ids: None,
            analysis_run_ids: None,
            template_name: Some("brief".to_owned()),
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("prepare named template");
    assert_eq!(row.template_profile_version_id, Some(active.id));
    let unknown = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            protocol_version_id: version_id,
            corpus_version_id: None,
            claim_ids: None,
            observation_ids: None,
            analysis_run_ids: None,
            template_name: Some("missing".to_owned()),
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await;
    assert!(matches!(unknown, Err(ResearchOutputStoreError::Invalid(_))));

    let template = template_for_output_tx(&mut tx, tenant, &row)
        .await
        .expect("template");
    assert_eq!(template["title"], "HTA brief");
    let artifact = build_artifact_tx(&mut tx, tenant, &row)
        .await
        .expect("artifact");
    let html = render_html(&artifact, &template);
    assert!(html.contains("HTA brief"), "the template title renders");
    assert!(html.contains("Findings"), "the template heading renders");
    assert!(html.contains("lang=\"pl\""), "the template locale renders");
    let csv = render_csv(&artifact, &template);
    assert!(csv.starts_with("kind (kind),statement (statement)"));

    // Dual control is read from the pinned profile at publish time.
    compile_output(&mut tx, tenant, seeded.project, row.id).await;
    let check = publish_check_tx(&mut tx, tenant, row.id)
        .await
        .expect("publish check");
    assert!(check.dual_control, "the pinned profile sets dual control");

    // Cross-tenant reads return nothing and cross-tenant prepare is refused.
    let foreign = prepare_tx(
        &mut tx,
        other_tenant,
        &NewResearchOutput {
            protocol_version_id: version_id,
            corpus_version_id: None,
            claim_ids: None,
            observation_ids: None,
            analysis_run_ids: None,
            template_name: None,
            created_by: None,
            created_by_kind: "user".to_owned(),
        },
    )
    .await;
    assert!(matches!(
        foreign,
        Err(ResearchOutputStoreError::NotFound(
            "research protocol version"
        ))
    ));
    let listed_other = output_list_tx(&mut tx, other_tenant, None, None, 20)
        .await
        .expect("list");
    assert!(listed_other.is_empty());
    let get_other = output_get_tx(&mut tx, other_tenant, row.id)
        .await
        .expect("get");
    assert!(get_other.is_none());

    // The snapshot and template columns are frozen and the row cannot be deleted (runtime).
    // Each refused statement aborts its transaction, so each probe opens its own scope.
    let mut probe = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope frozen");
    let frozen = sqlx::query(
        "UPDATE research_output SET snapshot_hash = $3 WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(row.id)
    .bind("00".repeat(32))
    .execute(&mut *probe)
    .await;
    assert!(
        frozen.is_err(),
        "the snapshot hash is not runtime-updatable"
    );
    probe.rollback().await.expect("rollback frozen");
    let mut probe = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope delete");
    let deleted = sqlx::query("DELETE FROM research_output WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant)
        .bind(row.id)
        .execute(&mut *probe)
        .await;
    assert!(deleted.is_err(), "the output cannot be deleted");
    probe.rollback().await.expect("rollback delete");
    tx.commit().await.expect("commit");

    // The guard trigger freezes the snapshot columns even for the superuser.
    let rewritten = sqlx::query(
        "UPDATE research_output SET snapshot = '{}'::jsonb WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(row.id)
    .execute(&db.super_pool)
    .await;
    assert!(rewritten.is_err(), "the snapshot columns are immutable");

    // The DocumentRef shape stays a plain JSON pair.
    let doc_ref = OutputDocumentRef {
        document_id: row.id,
        content_hash: row.snapshot_hash.clone(),
    };
    assert_eq!(
        serde_json::to_value(&doc_ref).expect("json")["document_id"],
        json!(row.id)
    );
}

/// R15.1 — the renderer accepts the legacy template shape (`language`, a `sections` object or
/// the seeded `sections` array) as well as the canonical `locale`/`headings`/`labels`; the
/// seeded HTA profile declares the canonical shape; and an output manifest carries the pinned
/// context (protocol and profile versions, source retrieval metadata, proposal versions,
/// rights snapshots).
#[tokio::test]
async fn output_template_accepts_legacy_shapes_and_manifest_carries_the_pinned_context() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-output-r151").await;
    let tenant = tenant_of(&seeded);
    let (_protocol_id, version_id, protocol_hash) =
        seed_protocol_version(&db, seeded.tenant, seeded.project, seeded.user, "r151").await;

    // Legacy shapes: a `language` locale and a `sections` object of heading overrides; the
    // seeded `sections` array names editorial sections and leaves the built-in headings.
    let artifact = json!({
        "snapshot_hash": "aa",
        "protocol": {"content_hash": protocol_hash},
        "claims": [],
        "observations": [],
        "analysis_runs": []
    });
    let legacy_object = json!({
        "title": "Raport",
        "language": "pl",
        "sections": {"summary": "Streszczenie", "claims": "Twierdzenia"}
    });
    let html = render_html(&artifact, &legacy_object);
    assert!(
        html.contains("lang=\"pl\""),
        "the legacy language sets the locale"
    );
    assert!(
        html.contains("Streszczenie"),
        "a sections-object heading renders"
    );
    assert!(
        html.contains("Twierdzenia"),
        "a sections-object heading renders"
    );
    let canonical = json!({
        "title": "Raport HTA",
        "locale": "pl",
        "sections": ["streszczenie", "metodyka"],
        "headings": {"summary": "Streszczenie"},
        "labels": {"statement": "Twierdzenie"}
    });
    let html = render_html(&artifact, &canonical);
    assert!(html.contains("lang=\"pl\""), "the canonical locale renders");
    assert!(
        html.contains("Streszczenie"),
        "the canonical heading renders"
    );
    // The seeded HTA definition declares the canonical shape for its Polish templates.
    let hta = conveyor_store::seed_organisation::ahtapol_hta_profile_definition();
    assert_eq!(hta["templates"]["hta_report_pl"]["locale"], json!("pl"));
    assert_eq!(
        hta["templates"]["hta_report_pl"]["headings"]["summary"],
        json!("Streszczenie")
    );
    assert_eq!(hta["templates"]["hta_report_en"]["locale"], json!("en"));
    assert_eq!(
        hta["templates"]["hta_report_en"]["headings"]["claims"],
        json!("Claims")
    );

    // A pinned profile, a source with rights, evidence linked to an accepted claim and one
    // extraction proposal and one appraisal draft.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let profile = profile_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfile {
            key: "r151-profile".to_owned(),
            name: "R151 profile".to_owned(),
            description: String::new(),
            meta: json!({}),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("profile");
    let version = profile_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfileVersion {
            profile_id: profile.id,
            definition: json!({"field": "hta"}),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("profile version");
    let active = profile_activate_tx(&mut tx, tenant, version.id, Some(seeded.user))
        .await
        .expect("activate");
    profile_pin_tx(
        &mut tx,
        tenant,
        &NewResearchProfilePin {
            project_id: seeded.project,
            profile_version_id: active.id,
            pinned_by: Some(seeded.user),
        },
    )
    .await
    .expect("pin");
    tx.commit().await.expect("commit");

    let source_hash = content_hash(&json!({"title": "WHO guideline"}));
    let source_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_source (tenant_id, kind, title, content_hash, rights, origin)
         VALUES ($1, 'guideline', 'WHO guideline', $2, $3, $4)
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(&source_hash)
    .bind(json!({"default_display": "internal", "export": true}))
    .bind(json!({"via": "test", "url": "https://example.org/guideline"}))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed research source");
    let evidence_hash = content_hash(&json!({"evidence": 1}));
    let evidence_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence
             (tenant_id, research_source_id, locator, content_hash, rights)
         VALUES ($1, $2, 'p. 3', $3, $4)
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(source_id)
    .bind(&evidence_hash)
    .bind(json!({"default_display": "internal", "export": true}))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed evidence");
    let (claim_id, _) = seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "proposed",
        "The guideline recommends the intervention.",
    )
    .await;
    sqlx::query(
        "INSERT INTO research_claim_evidence (tenant_id, claim_id, evidence_id, relation)
         VALUES ($1, $2, $3, 'supports')",
    )
    .bind(seeded.tenant)
    .bind(claim_id)
    .bind(evidence_id)
    .execute(&db.super_pool)
    .await
    .expect("link evidence");
    accept_claim(&db, seeded.tenant, claim_id, seeded.user).await;
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, kind, title, content_hash)
         VALUES ($1, $2, 'report', 'Guideline text', $3)
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(content_hash(&json!({"doc": 1})))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed document");
    sqlx::query(
        "INSERT INTO research_extraction_proposal
             (tenant_id, project_id, protocol_version_id, document_id, evidence_id, schema_key,
              fields, method, model, prompt_version, input_hash)
         VALUES ($1, $2, $3, $4, $5, 'market_evidence', '{}'::jsonb, 'inference', 'qwen-test',
                 'research.extract_propose/1', $6)",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(version_id)
    .bind(document_id)
    .bind(evidence_id)
    .bind("cc".repeat(32))
    .execute(&db.super_pool)
    .await
    .expect("seed extraction proposal");
    sqlx::query(
        "INSERT INTO research_appraisal_draft
             (tenant_id, project_id, protocol_version_id, target_kind, target_id, framework,
              judgements, method, model, prompt_version)
         VALUES ($1, $2, $3, 'claim', $4, 'grade', '{}'::jsonb, 'inference', 'qwen-test',
                 'research.appraise_draft/1')",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(version_id)
    .bind(claim_id)
    .execute(&db.super_pool)
    .await
    .expect("seed appraisal draft");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope 2");
    let (row, _) = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            protocol_version_id: version_id,
            corpus_version_id: None,
            claim_ids: None,
            observation_ids: None,
            analysis_run_ids: None,
            template_name: None,
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("prepare");
    assert_eq!(row.claim_ids, vec![claim_id]);
    let context = output_manifest_context_tx(&mut tx, tenant, &row)
        .await
        .expect("manifest context");
    assert_eq!(
        context
            .protocol
            .as_ref()
            .and_then(|value| value.get("content_hash")),
        Some(&json!(protocol_hash))
    );
    assert_eq!(
        context
            .profile
            .as_ref()
            .and_then(|value| value.get("version_id")),
        Some(&json!(active.id))
    );
    assert_eq!(context.sources.len(), 1, "one source retrieval entry");
    assert_eq!(context.sources[0]["source_id"], json!(source_id));
    assert_eq!(
        context.sources[0]["origin"]["url"],
        json!("https://example.org/guideline")
    );
    assert_eq!(context.rights.len(), 1, "one rights snapshot");
    assert_eq!(context.rights[0]["evidence_id"], json!(evidence_id));
    assert!(
        context
            .prompts
            .iter()
            .any(|prompt| prompt["kind"] == "extraction_proposal"),
        "the extraction proposal's model and prompt version are recorded"
    );
    assert!(
        context
            .prompts
            .iter()
            .any(|prompt| prompt["kind"] == "appraisal_draft"),
        "the appraisal draft's model and prompt version are recorded"
    );
    let documents = json!({
        "json": {"content_hash": "aa".repeat(32)},
        "html": {"content_hash": "bb".repeat(32)},
        "csv": {"content_hash": "cc".repeat(32)},
    });
    let manifest =
        build_output_manifest_with_context(&row, &documents, &"aa".repeat(32), &[], &context);
    assert_eq!(manifest["protocol"]["content_hash"], json!(protocol_hash));
    assert_eq!(manifest["profile"]["version_id"], json!(active.id));
    assert_eq!(manifest["sources"][0]["source_id"], json!(source_id));
    assert_eq!(manifest["rights"][0]["evidence_id"], json!(evidence_id));
    assert!(
        manifest["prompts"]
            .as_array()
            .expect("prompts array")
            .iter()
            .any(|prompt| prompt["model"] == "qwen-test"),
        "a manifest records the proposal model"
    );
    let _ = tx.rollback().await;
}

/// R15.3 — the publication pre-check returns the pinned profile's `publication.signoff` roles;
/// an output is publishable only once every role holds an approved `research.output.signoff`
/// approval over its exact compiled artifact hash; the claim's bilingual review fields render
/// into the artifact and CSV, and the manifest context carries the profile languages and the
/// template locale.
#[tokio::test]
async fn output_signoff_roles_gate_publication_and_bilingual_fields_render() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-output-r153").await;
    let tenant = tenant_of(&seeded);
    let (_protocol_id, version_id, _hash) =
        seed_protocol_version(&db, seeded.tenant, seeded.project, seeded.user, "r153").await;

    // The pinned profile declares two sign-off roles and two languages.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let profile = profile_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfile {
            key: "r153-profile".to_owned(),
            name: "R153 profile".to_owned(),
            description: String::new(),
            meta: json!({}),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("profile");
    let version = profile_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfileVersion {
            profile_id: profile.id,
            definition: json!({
                "languages": ["pl", "en"],
                "publication": {
                    "dual_control": true,
                    "signoff": ["clinical", "economic"]
                },
                "templates": {
                    "default": {
                        "title": "Raport HTA",
                        "locale": "pl",
                        "headings": {"claims": "Twierdzenia"}
                    }
                }
            }),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("profile version");
    let active = profile_activate_tx(&mut tx, tenant, version.id, Some(seeded.user))
        .await
        .expect("activate");
    profile_pin_tx(
        &mut tx,
        tenant,
        &NewResearchProfilePin {
            project_id: seeded.project,
            profile_version_id: active.id,
            pinned_by: Some(seeded.user),
        },
    )
    .await
    .expect("pin");
    tx.commit().await.expect("commit");

    // One claim carrying the bilingual review fields, linked to one evidence row while proposed,
    // then accepted.
    let claim_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_claim
             (tenant_id, protocol_version_id, kind, statement, assertion_basis, content_hash,
              state, meta)
         VALUES ($1, $2, 'finding', 'Polish guideline claim.', 'evidence', $3, 'proposed', $4)
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(version_id)
    .bind(content_hash(
        &json!({"statement": "Polish guideline claim."}),
    ))
    .bind(json!({"language": "pl", "translation_status": "original"}))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed claim");
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash)
         VALUES ($1, 'Polish guideline', $2) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(content_hash(&json!({"document": "pl"})))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed document");
    let evidence_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence
             (tenant_id, document_id, locator, content_hash, rights)
         VALUES ($1, $2, 'p. 1', $3, $4) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(document_id)
    .bind(content_hash(&json!({"document": "pl"})))
    .bind(json!({"default_display": "internal", "export": true}))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed evidence");
    sqlx::query(
        "INSERT INTO research_claim_evidence (tenant_id, claim_id, evidence_id, relation)
         VALUES ($1, $2, $3, 'supports')",
    )
    .bind(seeded.tenant)
    .bind(claim_id)
    .bind(evidence_id)
    .execute(&db.super_pool)
    .await
    .expect("link evidence");
    accept_claim(&db, seeded.tenant, claim_id, seeded.user).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope 2");
    let (row, _) = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            protocol_version_id: version_id,
            corpus_version_id: None,
            claim_ids: None,
            observation_ids: None,
            analysis_run_ids: None,
            template_name: None,
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("prepare");
    assert_eq!(row.claim_ids, vec![claim_id]);

    // The artifact renders the claim's bilingual review fields and the CSV carries the columns.
    let template = template_for_output_tx(&mut tx, tenant, &row)
        .await
        .expect("template");
    let artifact = build_artifact_tx(&mut tx, tenant, &row)
        .await
        .expect("artifact");
    assert_eq!(artifact["claims"][0]["language"], json!("pl"));
    assert_eq!(
        artifact["claims"][0]["translation_status"],
        json!("original")
    );
    let csv = render_csv(&artifact, &template);
    assert!(
        csv.starts_with("kind (kind),statement (statement)"),
        "the CSV header keeps its canonical prefix: {csv}"
    );
    assert!(csv.contains("language (language)"), "{csv}");
    assert!(
        csv.contains("translation_status (translation_status)"),
        "{csv}"
    );

    // The manifest context records the profile languages and the template locale.
    let context = output_manifest_context_tx(&mut tx, tenant, &row)
        .await
        .expect("manifest context");
    assert_eq!(context.translation["languages"], json!(["pl", "en"]));
    assert_eq!(context.translation["template_locale"], json!("pl"));

    // Compile, then the publication pre-check names both declared sign-off roles.
    let compiled = compile_output(&mut tx, tenant, seeded.project, row.id).await;
    assert_eq!(compiled.status, "compiled");
    let check = publish_check_tx(&mut tx, tenant, row.id)
        .await
        .expect("publish check");
    assert!(check.dual_control);
    assert_eq!(check.signoff_roles, vec!["clinical", "economic"]);
    let missing = conveyor_store::research_output::missing_output_signoffs_tx(
        &mut tx,
        tenant,
        &check.row,
        &check.signoff_roles,
    )
    .await
    .expect("missing signoffs");
    assert_eq!(missing, vec!["clinical", "economic"]);
    tx.commit().await.expect("commit");

    // One approved sign-off over the artifact leaves the other role missing.
    let artifact_hash = check.row.artifact_hash.clone().expect("artifact hash");
    sqlx::query(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, 'research.output.signoff', 'signoff', 'approved',
                 jsonb_build_object('target', 'research_output/' || $2::text, 'role', $3,
                                    'artifact_hash', $4))",
    )
    .bind(seeded.tenant)
    .bind(row.id)
    .bind("clinical")
    .bind(&artifact_hash)
    .execute(&db.super_pool)
    .await
    .expect("seed clinical sign-off");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope 3");
    let before = publish_check_tx(&mut tx, tenant, row.id)
        .await
        .expect("publish check");
    let missing = conveyor_store::research_output::missing_output_signoffs_tx(
        &mut tx,
        tenant,
        &before.row,
        &before.signoff_roles,
    )
    .await
    .expect("missing signoffs");
    assert_eq!(missing, vec!["economic"]);
    let _ = tx.rollback().await;

    // A sign-off over a different artifact hash does not count; both roles over the exact
    // artifact clear the check.
    sqlx::query(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, 'research.output.signoff', 'signoff', 'approved',
                 jsonb_build_object('target', 'research_output/' || $2::text, 'role', $3,
                                    'artifact_hash', $4))",
    )
    .bind(seeded.tenant)
    .bind(row.id)
    .bind("economic")
    .bind("ff".repeat(32))
    .execute(&db.super_pool)
    .await
    .expect("seed stale economic sign-off");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope 4");
    let before = publish_check_tx(&mut tx, tenant, row.id)
        .await
        .expect("publish check");
    let missing = conveyor_store::research_output::missing_output_signoffs_tx(
        &mut tx,
        tenant,
        &before.row,
        &before.signoff_roles,
    )
    .await
    .expect("missing signoffs");
    assert_eq!(
        missing,
        vec!["economic"],
        "a sign-off over another artifact hash does not count"
    );
    let _ = tx.rollback().await;

    sqlx::query(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, 'research.output.signoff', 'signoff', 'approved',
                 jsonb_build_object('target', 'research_output/' || $2::text, 'role', $3,
                                    'artifact_hash', $4))",
    )
    .bind(seeded.tenant)
    .bind(row.id)
    .bind("economic")
    .bind(&artifact_hash)
    .execute(&db.super_pool)
    .await
    .expect("seed economic sign-off");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope 5");
    let before = publish_check_tx(&mut tx, tenant, row.id)
        .await
        .expect("publish check");
    let missing = conveyor_store::research_output::missing_output_signoffs_tx(
        &mut tx,
        tenant,
        &before.row,
        &before.signoff_roles,
    )
    .await
    .expect("missing signoffs");
    assert!(missing.is_empty(), "both roles signed: {missing:?}");
    let _ = tx.rollback().await;
}

/// The prepared snapshot pins only a locked protocol version; a draft is refused at prepare and
/// a version that is no longer locked is refused at compile.
#[tokio::test]
async fn prepare_and_compile_refuse_an_unlocked_protocol_version() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-output-locked").await;
    let tenant = tenant_of(&seeded);

    let draft_protocol_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol (tenant_id, key, title, project_id)
         VALUES ($1, 'draft-protocol', 'Draft protocol', $2) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed draft protocol");
    let draft_definition = json!({"question": "Draft question"});
    let draft_version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol_version
             (tenant_id, protocol_id, version_no, definition, content_hash, status)
         VALUES ($1, $2, 1, $3, $4, 'draft') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(draft_protocol_id)
    .bind(&draft_definition)
    .bind(content_hash(&draft_definition))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed draft version");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let refused_draft = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            protocol_version_id: draft_version_id,
            corpus_version_id: None,
            claim_ids: None,
            observation_ids: None,
            analysis_run_ids: None,
            template_name: None,
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await;
    assert!(
        matches!(refused_draft, Err(ResearchOutputStoreError::Invalid(_))),
        "a draft protocol version cannot be prepared: {refused_draft:?}"
    );
    tx.rollback().await.expect("rollback draft probe");

    let (_protocol_id, version_id, _hash) =
        seed_protocol_version(&db, seeded.tenant, seeded.project, seeded.user, "locked").await;
    seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "accepted",
        "Supported claim.",
    )
    .await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope 2");
    let (row, _) = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            protocol_version_id: version_id,
            corpus_version_id: None,
            claim_ids: None,
            observation_ids: None,
            analysis_run_ids: None,
            template_name: None,
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("prepare from the locked version");
    tx.commit().await.expect("commit");

    // A version that loses its lock after prepare cannot compile. Out-of-band DB drift is
    // simulated with the immutability triggers bypassed (session_replication_role = replica),
    // as a DB-level actor could; the lifecycle trigger refuses the flip otherwise.
    let mut drift = db.super_pool.begin().await.expect("drift tx");
    sqlx::query("SET LOCAL session_replication_role = 'replica'")
        .execute(&mut *drift)
        .await
        .expect("bypass triggers for the drift simulation");
    sqlx::query(
        "UPDATE research_protocol_version SET status = 'draft' WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(version_id)
    .execute(&mut *drift)
    .await
    .expect("flip the version to draft");
    drift.commit().await.expect("commit the drift simulation");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope 3");
    let refused_compile = compile_check_tx(&mut tx, tenant, row.id).await;
    assert!(
        matches!(refused_compile, Err(ResearchOutputStoreError::Invalid(_))),
        "a version that is no longer locked cannot compile: {refused_compile:?}"
    );
}

/// The analysis result bytes copied into the artifact must still hash to the run's pinned
/// `result_hash`; a tampered or missing body is refused by both compile check and artifact build.
#[tokio::test]
async fn compile_refuses_an_analysis_result_whose_body_does_not_match_its_hash() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-output-body-hash").await;
    let tenant = tenant_of(&seeded);
    let (_protocol_id, version_id, _hash) =
        seed_protocol_version(&db, seeded.tenant, seeded.project, seeded.user, "body").await;
    seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "accepted",
        "Supported claim.",
    )
    .await;
    let (run_id, _manifest_hash, _result_hash) = seed_analysis_run(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        json!({"pooled_effect": 0.2}),
    )
    .await;
    let result_document_id: Uuid = sqlx::query_scalar(
        "SELECT result_document_id FROM research_analysis_run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(run_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("read result document id");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (row, _) = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            protocol_version_id: version_id,
            corpus_version_id: None,
            claim_ids: None,
            observation_ids: None,
            analysis_run_ids: None,
            template_name: None,
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("prepare");
    tx.commit().await.expect("commit");

    sqlx::query(
        "UPDATE document SET body = '{\"pooled_effect\": 9.9}' WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(result_document_id)
    .execute(&db.super_pool)
    .await
    .expect("tamper the result body");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope 2");
    let refused_artifact = build_artifact_tx(&mut tx, tenant, &row).await;
    assert!(
        matches!(refused_artifact, Err(ResearchOutputStoreError::Invalid(_))),
        "artifact build must refuse a result body that does not match its hash: {refused_artifact:?}"
    );
    let refused_compile = compile_check_tx(&mut tx, tenant, row.id).await;
    assert!(
        matches!(refused_compile, Err(ResearchOutputStoreError::Invalid(_))),
        "compile check must refuse a result body that does not match its hash: {refused_compile:?}"
    );
}

/// `verify_output_tx` re-hashes the stored snapshot and manifest, so a manifest edited after
/// compilation is reported as a `manifest_hash` mismatch.
#[tokio::test]
async fn verify_output_reports_a_manifest_hash_mismatch() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-output-manifest-hash").await;
    let tenant = tenant_of(&seeded);
    let (_protocol_id, version_id, _hash) =
        seed_protocol_version(&db, seeded.tenant, seeded.project, seeded.user, "manifest").await;
    seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "accepted",
        "Supported claim.",
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (row, _) = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            protocol_version_id: version_id,
            corpus_version_id: None,
            claim_ids: None,
            observation_ids: None,
            analysis_run_ids: None,
            template_name: None,
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("prepare");
    compile_output(&mut tx, tenant, seeded.project, row.id).await;
    let clean = verify_output_tx(&mut tx, tenant, row.id)
        .await
        .expect("verify clean output");
    assert!(clean.verified, "clean mismatches: {:?}", clean.mismatches);
    tx.commit().await.expect("commit");

    // The compiled row is guarded against UPDATE; simulate out-of-band tampering with the
    // immutability triggers bypassed (session_replication_role = replica), as a DB-level actor
    // with schema rights could.
    let mut tamper = db.super_pool.begin().await.expect("tamper tx");
    sqlx::query("SET LOCAL session_replication_role = 'replica'")
        .execute(&mut *tamper)
        .await
        .expect("bypass triggers");
    sqlx::query(
        "UPDATE research_output
            SET manifest = jsonb_set(manifest, '{artifact_hash}', to_jsonb('ff'::text))
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(row.id)
    .execute(&mut *tamper)
    .await
    .expect("tamper the manifest");
    tamper.commit().await.expect("commit tamper");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope 2");
    let drifted = verify_output_tx(&mut tx, tenant, row.id)
        .await
        .expect("verify tampered output");
    assert!(!drifted.verified);
    assert!(
        drifted
            .mismatches
            .iter()
            .any(|mismatch| mismatch.contains("manifest_hash")),
        "the manifest hash mismatch is reported: {:?}",
        drifted.mismatches
    );
}

/// Publication re-checks the declared sign-off roles and the pinned dual-control quorum at the
/// apply point, so a direct approval row cannot publish a non-conforming output.
#[tokio::test]
async fn publication_rechecks_signoffs_and_dual_control_quorum() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-output-publish-checks").await;
    let tenant = tenant_of(&seeded);
    let (_protocol_id, version_id, _hash) =
        seed_protocol_version(&db, seeded.tenant, seeded.project, seeded.user, "publish").await;
    seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "accepted",
        "Supported claim.",
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let profile = profile_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfile {
            key: "r153-publish-profile".to_owned(),
            name: "Publish profile".to_owned(),
            description: String::new(),
            meta: json!({}),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("profile");
    let definition = json!({
        "publication": {"dual_control": true, "signoff": ["clinical"]}
    });
    let version = profile_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfileVersion {
            profile_id: profile.id,
            definition,
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("profile version");
    let active = profile_activate_tx(&mut tx, tenant, version.id, Some(seeded.user))
        .await
        .expect("activate");
    profile_pin_tx(
        &mut tx,
        tenant,
        &NewResearchProfilePin {
            project_id: seeded.project,
            profile_version_id: active.id,
            pinned_by: Some(seeded.user),
        },
    )
    .await
    .expect("pin");
    let (row, _) = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            protocol_version_id: version_id,
            corpus_version_id: None,
            claim_ids: None,
            observation_ids: None,
            analysis_run_ids: None,
            template_name: None,
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("prepare");
    let compiled = compile_output(&mut tx, tenant, seeded.project, row.id).await;
    let artifact_hash = compiled.artifact_hash.clone().expect("artifact hash");
    tx.commit().await.expect("commit");

    let target = format!("research_output/{}", row.id);

    // Quorum of 2 but no sign-off: refused.
    let no_signoff = seed_publication_approval(&db, seeded.tenant, &target, 2).await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope 2");
    let refused =
        apply_output_publish_tx(&mut tx, tenant, row.id, no_signoff, Some(seeded.user)).await;
    assert!(
        matches!(refused, Err(ResearchOutputStoreError::ApprovalNotPassed)),
        "missing sign-off must refuse publication: {refused:?}"
    );

    // Sign-off present but a single-decision approval under dual control: refused.
    sqlx::query(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, 'research.output.signoff', 'signoff', 'approved',
                 jsonb_build_object('target', $2, 'role', 'clinical', 'artifact_hash', $3))",
    )
    .bind(seeded.tenant)
    .bind(&target)
    .bind(&artifact_hash)
    .execute(&db.super_pool)
    .await
    .expect("seed sign-off");
    let single_control = seed_publication_approval(&db, seeded.tenant, &target, 1).await;
    let refused =
        apply_output_publish_tx(&mut tx, tenant, row.id, single_control, Some(seeded.user)).await;
    assert!(
        matches!(refused, Err(ResearchOutputStoreError::ApprovalNotPassed)),
        "dual control requires a two-decision approval: {refused:?}"
    );

    // Sign-off present and dual-control quorum met: publishes.
    let dual_control = seed_publication_approval(&db, seeded.tenant, &target, 2).await;
    let published =
        apply_output_publish_tx(&mut tx, tenant, row.id, dual_control, Some(seeded.user))
            .await
            .expect("publish with sign-off and dual-control quorum");
    assert_eq!(published.status, "published");
}

/// The seeded Polish HTA template renders its `zrodla` section with the Polish heading and the
/// Polish claim/observation labels in the sources list.
#[test]
fn polish_hta_template_renders_sources_heading_and_labels() {
    let hta = conveyor_store::seed_organisation::ahtapol_hta_profile_definition();
    assert_eq!(
        hta["templates"]["hta_report_pl"]["headings"]["sources"],
        json!("Źródła")
    );
    let template = hta["templates"]["hta_report_pl"].clone();
    let artifact = json!({
        "snapshot_hash": "aa",
        "protocol": {"content_hash": "bb"},
        "claims": [
            {"id": "c1", "kind": "finding", "statement": "S", "assertion_basis": "evidence",
             "interpretation_state": null, "content_hash": "dd",
             "evidence": [{"evidence_id": "e1"}]}
        ],
        "observations": [
            {"id": "o1", "evidence_id": "e2", "subject": "s", "field": "f",
             "content_hash": "cc"}
        ],
        "analysis_runs": []
    });
    let html = render_html(&artifact, &template);
    assert!(html.contains("<section id=\"zrodla\">"), "{html}");
    assert!(html.contains("<h2>Źródła</h2>"), "{html}");
    assert!(
        html.contains("<strong>Twierdzenie</strong>"),
        "the sources list uses the template claim label: {html}"
    );
    assert!(
        html.contains("<strong>Obserwacja</strong>"),
        "the sources list uses the template observation label: {html}"
    );
}

/// R20.4 — a published output is withdrawn or superseded only through the human store action,
/// the successor links back, and `canonical_counts_hash` detects any count drift.
#[tokio::test]
async fn a_published_output_is_withdrawn_or_superseded_and_counts_drift_is_detected() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-output-r20d").await;
    let tenant = tenant_of(&seeded);
    let (_protocol_id, version_id, _hash) =
        seed_protocol_version(&db, seeded.tenant, seeded.project, seeded.user, "withdraw").await;
    seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "accepted",
        "Supported claim.",
    )
    .await;

    // Prepare, compile and publish output A.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (row_a, _) = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            protocol_version_id: version_id,
            corpus_version_id: None,
            claim_ids: None,
            observation_ids: None,
            analysis_run_ids: None,
            template_name: None,
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("prepare A");
    let compiled_a = compile_output(&mut tx, tenant, seeded.project, row_a.id).await;
    assert_eq!(compiled_a.status, "compiled");
    assert_eq!(
        compiled_a.manifest["counts"],
        json!({"claims": 1, "observations": 0, "analysis_runs": 0})
    );
    let expected_counts_hash = canonical_counts_hash(&compiled_a.snapshot);
    assert_eq!(
        compiled_a.manifest["canonical_counts_hash"],
        json!(expected_counts_hash)
    );
    tx.commit().await.expect("commit compile A");
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope publish A");
    let approval_a = seed_publication_approval(
        &db,
        seeded.tenant,
        &format!("research_output/{}", row_a.id),
        1,
    )
    .await;
    let published_a =
        apply_output_publish_tx(&mut tx, tenant, row_a.id, approval_a, Some(seeded.user))
            .await
            .expect("publish A");
    assert_eq!(published_a.status, "published");
    tx.commit().await.expect("commit publish A");

    // A clean verify passes with the canonical counts pinned.
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope verify");
    let clean = verify_output_tx(&mut tx, tenant, row_a.id)
        .await
        .expect("verify A");
    assert!(
        clean.verified,
        "a clean output verifies: {:?}",
        clean.mismatches
    );

    // Count drift: a tampered manifest counts value is detected by verify_output_tx. The
    // compiled manifest is frozen by the trigger, so the drift is written with triggers
    // bypassed as an out-of-band DB actor could.
    let mut drift = db.super_pool.begin().await.expect("drift tx");
    sqlx::query("SET LOCAL session_replication_role = 'replica'")
        .execute(&mut *drift)
        .await
        .expect("bypass triggers for drift");
    sqlx::query(
        "UPDATE research_output
            SET manifest = jsonb_set(manifest, '{counts,claims}', '99'::jsonb)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(row_a.id)
    .execute(&mut *drift)
    .await
    .expect("tamper manifest counts");
    drift.commit().await.expect("commit drift");
    let drifted = verify_output_tx(&mut tx, tenant, row_a.id)
        .await
        .expect("verify drifted");
    assert!(!drifted.verified);
    assert!(
        drifted
            .mismatches
            .iter()
            .any(|item| item.starts_with("counts:")),
        "count drift is detected: {:?}",
        drifted.mismatches
    );
    // Restore the true manifest (bypassing the freeze trigger again).
    let mut restore = db.super_pool.begin().await.expect("restore tx");
    sqlx::query("SET LOCAL session_replication_role = 'replica'")
        .execute(&mut *restore)
        .await
        .expect("bypass triggers for restore");
    sqlx::query(
        "UPDATE research_output
            SET manifest = jsonb_set(manifest, '{counts,claims}', '1'::jsonb)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant)
    .bind(row_a.id)
    .execute(&mut *restore)
    .await
    .expect("restore manifest counts");
    restore.commit().await.expect("commit restore");

    // Output B pins a different snapshot (a second accepted claim), so it can supersede A.
    seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "accepted",
        "Second supported claim.",
    )
    .await;
    let (row_b, _) = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            protocol_version_id: version_id,
            corpus_version_id: None,
            claim_ids: None,
            observation_ids: None,
            analysis_run_ids: None,
            template_name: None,
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("prepare B");
    assert_ne!(row_b.snapshot_hash, row_a.snapshot_hash);
    assert_eq!(canonical_counts(&row_b.snapshot)["claims"], json!(2));

    // Supersede refuses a successor whose snapshot equals the predecessor's and a
    // non-published predecessor.
    let same =
        output_supersede_tx(&mut tx, tenant, row_a.id, row_a.id, Some(seeded.user), "").await;
    assert!(matches!(same, Err(ResearchOutputStoreError::Invalid(_))));
    let not_published =
        output_supersede_tx(&mut tx, tenant, row_b.id, row_a.id, Some(seeded.user), "").await;
    assert!(matches!(
        not_published,
        Err(ResearchOutputStoreError::Invalid(_))
    ));

    // Supersede A with B: A becomes superseded (who and why), B links back.
    let (predecessor, successor) = output_supersede_tx(
        &mut tx,
        tenant,
        row_a.id,
        row_b.id,
        Some(seeded.user),
        "erratum",
    )
    .await
    .expect("supersede A with B");
    assert_eq!(predecessor.status, "superseded");
    assert_eq!(predecessor.withdrawn_by, Some(seeded.user));
    assert_eq!(predecessor.withdraw_reason, "erratum");
    assert_eq!(successor.supersedes_id, Some(row_a.id));

    // A superseded output cannot be published, compiled or withdrawn again.
    let again = publish_check_tx(&mut tx, tenant, row_a.id).await;
    assert!(matches!(again, Err(ResearchOutputStoreError::Withdrawn(_))));
    let withdraw_again = output_withdraw_tx(&mut tx, tenant, row_a.id, Some(seeded.user), "").await;
    assert!(matches!(
        withdraw_again,
        Err(ResearchOutputStoreError::Invalid(_))
    ));

    // A prepared output cannot be withdrawn: only a published output can.
    let prepared_withdraw =
        output_withdraw_tx(&mut tx, tenant, row_b.id, Some(seeded.user), "").await;
    assert!(matches!(
        prepared_withdraw,
        Err(ResearchOutputStoreError::Invalid(_))
    ));

    // Publish B (linked successor) and withdraw it: the human store action moves it once.
    let compiled_b = compile_output(&mut tx, tenant, seeded.project, row_b.id).await;
    tx.commit().await.expect("commit compile B");
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope publish B");
    let approval_b = seed_publication_approval(
        &db,
        seeded.tenant,
        &format!("research_output/{}", row_b.id),
        1,
    )
    .await;
    apply_output_publish_tx(&mut tx, tenant, row_b.id, approval_b, Some(seeded.user))
        .await
        .expect("publish B");
    let withdrawn = output_withdraw_tx(&mut tx, tenant, row_b.id, Some(seeded.user), "retracted")
        .await
        .expect("withdraw B");
    assert_eq!(withdrawn.status, "withdrawn");
    assert_eq!(withdrawn.withdrawn_by, Some(seeded.user));
    assert_eq!(withdrawn.withdraw_reason, "retracted");
    assert_eq!(withdrawn.supersedes_id, Some(row_a.id));
    let _ = compiled_b;
    tx.commit().await.expect("commit withdraw B");
}

/// R20-AUDIT-2 — the publication policy and sign-off roles come from the output's pinned
/// profile version (`template_profile_version_id`), never from the project's pin at decision
/// time: re-pinning the project to a laxer profile after compilation cannot drop the gates.
#[tokio::test]
async fn pinned_publication_policy_survives_a_later_laxer_pin() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-output-pinned-policy").await;
    let tenant = tenant_of(&seeded);
    let (_protocol_id, version_id, _hash) = seed_protocol_version(
        &db,
        seeded.tenant,
        seeded.project,
        seeded.user,
        "pinned-policy",
    )
    .await;
    seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "accepted",
        "Supported claim.",
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let strict = profile_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfile {
            key: "r20audit-strict".to_owned(),
            name: "Strict publication profile".to_owned(),
            description: String::new(),
            meta: json!({}),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("strict profile");
    let strict_version = profile_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfileVersion {
            profile_id: strict.id,
            definition: json!({
                "publication": {"dual_control": true, "signoff": ["clinical"]},
                "templates": {
                    "default": {
                        "title": "Strict report",
                        "locale": "en",
                        "headings": {"summary": "Summary", "claims": "Claims"},
                        "labels": {"statement": "Statement"}
                    }
                }
            }),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("strict profile version");
    let strict_active = profile_activate_tx(&mut tx, tenant, strict_version.id, Some(seeded.user))
        .await
        .expect("activate strict");
    profile_pin_tx(
        &mut tx,
        tenant,
        &NewResearchProfilePin {
            project_id: seeded.project,
            profile_version_id: strict_active.id,
            pinned_by: Some(seeded.user),
        },
    )
    .await
    .expect("pin strict");
    let (row, _) = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            protocol_version_id: version_id,
            corpus_version_id: None,
            claim_ids: None,
            observation_ids: None,
            analysis_run_ids: None,
            template_name: None,
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("prepare");
    let compiled = compile_output(&mut tx, tenant, seeded.project, row.id).await;
    assert_eq!(compiled.status, "compiled");
    assert_eq!(
        compiled.template_profile_version_id,
        Some(strict_active.id),
        "the output records the profile version it was prepared under"
    );

    // Re-pin the project to a laxer profile after the output was compiled.
    let lax = profile_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfile {
            key: "r20audit-lax".to_owned(),
            name: "Lax publication profile".to_owned(),
            description: String::new(),
            meta: json!({}),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("lax profile");
    let lax_version = profile_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProfileVersion {
            profile_id: lax.id,
            definition: json!({"publication": {"dual_control": false, "signoff": []}}),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("lax profile version");
    let lax_active = profile_activate_tx(&mut tx, tenant, lax_version.id, Some(seeded.user))
        .await
        .expect("activate lax");
    profile_pin_tx(
        &mut tx,
        tenant,
        &NewResearchProfilePin {
            project_id: seeded.project,
            profile_version_id: lax_active.id,
            pinned_by: Some(seeded.user),
        },
    )
    .await
    .expect("pin lax");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope 2");
    let check = publish_check_tx(&mut tx, tenant, row.id)
        .await
        .expect("publish check");
    assert!(
        check.dual_control,
        "the output's pinned strict profile still requires dual control"
    );
    assert_eq!(check.signoff_roles, vec!["clinical".to_owned()]);
    let missing = missing_output_signoffs_tx(&mut tx, tenant, &check.row, &check.signoff_roles)
        .await
        .expect("missing signoffs");
    assert_eq!(
        missing,
        vec!["clinical".to_owned()],
        "the strict profile's sign-off role is still required"
    );
    tx.rollback().await.expect("rollback");
}

/// R20-AUDIT-5 — the evidence rights of an output include the evidence behind indirect
/// analysis inputs: an observation input resolves to its evidence row and a claim input to its
/// linked evidence rows, so compile/export rights checks see the whole transitive set.
#[tokio::test]
async fn output_evidence_rights_include_evidence_behind_indirect_analysis_inputs() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-output-indirect-rights").await;
    let tenant = tenant_of(&seeded);
    let (_protocol_id, version_id, _hash) =
        seed_protocol_version(&db, seeded.tenant, seeded.project, seeded.user, "indirect").await;

    let hidden_hash = "cd".repeat(32);
    let hidden_document: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash)
         VALUES ($1, 'Hidden evidence document', $2) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(&hidden_hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed hidden document");
    let hidden_evidence: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence (tenant_id, document_id, locator, content_hash, rights)
         VALUES ($1, $2, 'p. 1', $3, '{\"display\": false}'::jsonb) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(hidden_document)
    .bind(&hidden_hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed hidden evidence");

    let observation: Uuid = sqlx::query_scalar(
        "INSERT INTO research_observation
             (tenant_id, protocol_version_id, evidence_id, subject, field, value, content_hash)
         VALUES ($1, $2, $3, 'subject', 'effect', '{\"value\": 0.2}'::jsonb, $4) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(version_id)
    .bind(hidden_evidence)
    .bind("ef".repeat(32))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed observation");

    let claim: Uuid = sqlx::query_scalar(
        "INSERT INTO research_claim
             (tenant_id, protocol_version_id, kind, statement, assertion_basis, content_hash)
         VALUES ($1, $2, 'finding', 'Supported claim.', 'evidence', $3) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(version_id)
    .bind(content_hash(&json!({"statement": "Supported claim."})))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed claim");
    sqlx::query(
        "INSERT INTO research_claim_evidence (tenant_id, claim_id, evidence_id, relation)
         VALUES ($1, $2, $3, 'supports')",
    )
    .bind(seeded.tenant)
    .bind(claim)
    .bind(hidden_evidence)
    .execute(&db.super_pool)
    .await
    .expect("link claim evidence");

    // One analysis run (seeded through the known-good helper) whose spec names the observation
    // and the claim as inputs — no direct evidence input. The evidence behind both must still
    // be collected.
    let (seed_run, _manifest_hash, _result_hash) = seed_analysis_run(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        json!({"ok": true}),
    )
    .await;
    let parameters = json!({"studies": []});
    let tolerance = json!({"relative": 1e-9, "absolute": 1e-12});
    let inputs = json!([
        {"kind": "research_observation", "id": observation},
        {"kind": "research_claim", "id": claim}
    ]);
    let spec_hash = content_hash(&json!({
        "protocol_version_id": version_id,
        "method": "meta_analysis",
        "use_mode": "publication",
        "estimand": "pooled effect",
        "parameters": parameters,
        "inputs": inputs,
        "tolerance": tolerance,
    }));
    let spec_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_analysis_spec
             (tenant_id, project_id, protocol_version_id, method, use_mode, estimand, parameters,
              inputs, tolerance, canonical_hash)
         VALUES ($1, $2, $3, 'meta_analysis', 'publication', 'pooled effect', $4, $5, $6, $7)
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(version_id)
    .bind(&parameters)
    .bind(&inputs)
    .bind(&tolerance)
    .bind(&spec_hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed indirect analysis spec");
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO research_analysis_run
             (tenant_id, spec_id, executor_kind, engine, engine_version, use_mode, tolerances,
              result_document_id, result_hash, manifest, manifest_hash)
         SELECT tenant_id, $3, executor_kind, engine, engine_version, use_mode, tolerances,
                result_document_id, result_hash, manifest, manifest_hash
           FROM research_analysis_run
          WHERE tenant_id = $1 AND id = $2
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seed_run)
    .bind(spec_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed indirect analysis run");
    sqlx::query(
        "INSERT INTO research_diagnostic_decision (tenant_id, run_id, decision, note)
         VALUES ($1, $2, 'accepted', 'seeded accepted')",
    )
    .bind(seeded.tenant)
    .bind(run)
    .execute(&db.super_pool)
    .await
    .expect("seed accepted diagnostic decision");

    let snapshot = json!({"schema": "conveyor.research.output_snapshot/1", "indirect": true});
    let output_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_output
             (tenant_id, project_id, protocol_version_id, analysis_run_ids, snapshot,
              snapshot_hash, template_name, status, created_by_kind)
         VALUES ($1, $2, $3, ARRAY[$4]::uuid[], $5, $6, 'default', 'prepared', 'user')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(version_id)
    .bind(run)
    .bind(&snapshot)
    .bind(content_hash(&snapshot))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed prepared output");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let row = output_get_tx(&mut tx, tenant, output_id)
        .await
        .expect("output get")
        .expect("the seeded output");
    let rights = output_evidence_rights_tx(&mut tx, tenant, &row)
        .await
        .expect("collect evidence rights");
    let hidden = rights
        .iter()
        .find(|(id, _)| *id == hidden_evidence)
        .unwrap_or_else(|| {
            panic!("the evidence behind the indirect inputs is collected: {rights:?}")
        });
    assert_eq!(hidden.1, json!({"display": false}));
    tx.rollback().await.expect("rollback");
}
