//! R17-C of the research capability (tracking issue #3423): the analysis-run and output
//! manifests pin the project's accepted terminology/mapping versions.
//!
//! `cargo test -p conveyor-store --test integration research_r17_manifests`.
//!
//! Fixtures run as the superuser (the positive control); the behaviour under test — the
//! project-scoped terminology block in both manifests, its effect on the manifest hash and the
//! drift checks in `snapshot_verify_tx` / `verify_output_tx` — runs as `conveyor_runtime` in a
//! tenant-scoped transaction.
//!
//! @verify=R17.3 an analysis manifest and an output manifest pin the project's accepted
//! terminology mappings (mapping id, claim id, content hash), exclude other projects and
//! non-accepted claims, change hash when an accepted mapping is added, and verify cleanly until
//! the accepted mappings drift from the manifest's block.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use conveyor_store::begin_scoped;
use conveyor_store::document::{NewDocument, create_document_tx};
use conveyor_store::record::record_page::sha256_hex;
use conveyor_store::research_analysis::{
    AnalysisInputRef, ManifestParts, NewAnalysisRun, NewAnalysisSpec, build_manifest_with_context,
    default_tolerance, manifest_context_tx, manifest_hash as analysis_manifest_hash,
    manifest_inputs_tx, run_insert_tx, snapshot_verify_tx, spec_create_or_get_tx,
};
use conveyor_store::research_output::{
    NewCompiledOutput, NewResearchOutput, build_artifact_tx, build_output_manifest_with_context,
    compile_check_tx, create_publication_asset_tx, manifest_hash as output_manifest_hash,
    mark_compiled_tx, output_approvals_tx, output_manifest_context_tx, prepare_tx, render_csv,
    render_html, render_json, template_for_output_tx, verify_output_tx,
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

/// A second project in the same tenant (same programme as the seeded project).
async fn seed_other_project(db: &support::TestDb, seeded: &support::Seeded, key: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id, project_type_code, owner_user_id)
         VALUES ($1, $2, $3, $4, 'delivery', $5) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(format!("proj-{key}"))
    .bind(format!("Project {key}"))
    .bind(seeded.programme)
    .bind(seeded.user)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed other project")
}

/// One locked protocol version anchored to a project, seeded as the superuser.
async fn seed_protocol_version(
    db: &support::TestDb,
    tenant: Uuid,
    project: Uuid,
    user: Uuid,
    key: &str,
) -> (Uuid, Uuid) {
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
    let definition = json!({"question": "Does the intervention work?"});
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
    (protocol_id, version_id)
}

/// One hash-pinned input document in a project, seeded as the superuser.
async fn seed_input_document(db: &support::TestDb, tenant: Uuid, project: Uuid, key: &str) -> Uuid {
    let hash = content_hash(&json!({"input": key}));
    sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, kind, title, content_hash)
         VALUES ($1, $2, 'report', $3, $4)
         RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .bind(format!("Input document {key}"))
    .bind(&hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed input document")
}

/// One claim row in a chosen state, seeded as the superuser.
async fn seed_claim(
    db: &support::TestDb,
    tenant: Uuid,
    protocol_version_id: Uuid,
    user: Uuid,
    kind: &str,
    state: &str,
    statement: &str,
) -> Uuid {
    let hash = content_hash(&json!({"statement": statement}));
    if state == "accepted" {
        let approval_id = seed_approval(db, tenant, "research.claim.accept").await;
        sqlx::query_scalar(
            "INSERT INTO research_claim
                 (tenant_id, protocol_version_id, kind, statement, assertion_basis, content_hash,
                  state, accepted_by, accepted_at, approval_id)
             VALUES ($1, $2, $3, $4, 'evidence', $5, 'accepted', $6, now(), $7)
             RETURNING id",
        )
        .bind(tenant)
        .bind(protocol_version_id)
        .bind(kind)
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
             VALUES ($1, $2, $3, $4, 'evidence', $5, $6)
             RETURNING id",
        )
        .bind(tenant)
        .bind(protocol_version_id)
        .bind(kind)
        .bind(statement)
        .bind(&hash)
        .bind(state)
        .fetch_one(&db.super_pool)
        .await
        .expect("seed claim")
    }
}

/// One mapping row for a claim, seeded as the superuser. `from_vocabulary = icd11`,
/// `to_vocabulary = snomed`, `relation = exact`, `method = expert_panel`, `confidence = 0.8`.
async fn seed_mapping(
    db: &support::TestDb,
    tenant: Uuid,
    project_id: Uuid,
    claim_id: Uuid,
    from_code: &str,
    to_code: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO research_terminology_mapping
             (tenant_id, project_id, claim_id, from_vocabulary, from_code, to_vocabulary,
              to_code, relation, method, confidence)
         VALUES ($1, $2, $3, 'icd11', $4, 'snomed', $5, 'exact', 'expert_panel', 0.8)
         RETURNING id",
    )
    .bind(tenant)
    .bind(project_id)
    .bind(claim_id)
    .bind(from_code)
    .bind(to_code)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed mapping")
}

/// One accepted mapping claim and its mapping in a project, seeded as the superuser.
#[allow(clippy::too_many_arguments)]
async fn seed_accepted_mapping(
    db: &support::TestDb,
    tenant: Uuid,
    project_id: Uuid,
    protocol_version_id: Uuid,
    user: Uuid,
    statement: &str,
    from_code: &str,
    to_code: &str,
) -> (Uuid, Uuid) {
    let claim_id = seed_claim(
        db,
        tenant,
        protocol_version_id,
        user,
        "mapping",
        "accepted",
        statement,
    )
    .await;
    let mapping_id = seed_mapping(db, tenant, project_id, claim_id, from_code, to_code).await;
    (claim_id, mapping_id)
}

/// The canonical manifest entry for one of the mappings [`seed_accepted_mapping`] writes.
fn expected_entry(mapping_id: Uuid, claim_id: Uuid, from_code: &str, to_code: &str) -> Value {
    let mut entry = json!({
        "mapping_id": mapping_id,
        "claim_id": claim_id,
        "from_vocabulary": "icd11",
        "from_code": from_code,
        "to_vocabulary": "snomed",
        "to_code": to_code,
        "relation": "exact",
        "method": "expert_panel",
        "confidence": 0.8,
    });
    let hash = content_hash(&entry);
    entry["content_hash"] = json!(hash);
    entry
}

fn new_analysis_spec(project_id: Uuid, version_id: Uuid, document_id: Uuid) -> NewAnalysisSpec {
    NewAnalysisSpec {
        use_mode: None,
        project_id,
        protocol_version_id: Some(version_id),
        method: "meta_analysis".to_owned(),
        estimand: "pooled effect".to_owned(),
        parameters: json!({"studies": []}),
        inputs: vec![AnalysisInputRef {
            kind: "document".to_owned(),
            id: document_id,
        }],
        tolerance: default_tolerance("meta_analysis"),
        created_by: None,
    }
}

/// Store one hash-pinned result document as the runtime role and return its id and hash.
async fn store_result_document(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    result: &Value,
) -> (Uuid, String) {
    let body = serde_json::to_string(result).expect("serialise result");
    let hash = sha256_hex(body.as_bytes());
    let id = Uuid::now_v7();
    create_document_tx(
        &mut *conn,
        tenant,
        &NewDocument {
            id,
            project_id: Some(project_id),
            card_id: None,
            parent_document_id: None,
            kind: "report".to_owned(),
            title: "Research analysis result — meta_analysis".to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(hash.clone()),
            body: Some(body),
            external_ref: None,
            meta: json!({"result_hash": hash}),
            publishable: false,
            category: Some("research_analysis".to_owned()),
            unit: None,
            created_by: None,
            updated_by: None,
        },
    )
    .await
    .expect("store result document");
    (id, hash)
}

/// One compiled output driven through the store exactly as `research.output_compile` does,
/// including the pinned manifest context.
async fn compile_output_tx(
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
                content_hash: Some(hash),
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
    let context = output_manifest_context_tx(&mut *tx, tenant, &row)
        .await
        .expect("manifest context");
    let manifest =
        build_output_manifest_with_context(&row, &documents, &json_hash, &approvals, &context);
    let manifest_hash = output_manifest_hash(&manifest);
    let governed_asset_id = create_publication_asset_tx(
        &mut *tx,
        tenant,
        &row,
        &json_hash,
        &format!("Research output {output_id}"),
        None,
    )
    .await
    .expect("publication asset");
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
    .expect("mark compiled")
}

/// R17-C — an analysis manifest pins only the project's accepted mappings, in mapping-id
/// order, with a canonical content hash; adding an accepted mapping changes the manifest hash.
#[tokio::test]
async fn analysis_manifest_pins_project_accepted_mappings() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r17-analysis-manifest").await;
    let tenant = tenant_of(&seeded);
    let (_, version_id) = seed_protocol_version(
        &db,
        seeded.tenant,
        seeded.project,
        seeded.user,
        "r17-analysis-main",
    )
    .await;
    let other_project = seed_other_project(&db, &seeded, "r17-analysis-other").await;
    let (_, other_version_id) = seed_protocol_version(
        &db,
        seeded.tenant,
        other_project,
        seeded.user,
        "r17-analysis-other",
    )
    .await;
    let input_document_id =
        seed_input_document(&db, seeded.tenant, seeded.project, "r17-analysis-main").await;

    let (claim_id, mapping_id) = seed_accepted_mapping(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        seeded.user,
        "ICD-11 C1 maps to SNOMED S1",
        "C1",
        "S1",
    )
    .await;
    // A mapping whose claim is not accepted, in the same project.
    let proposed_claim = seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "mapping",
        "proposed",
        "Proposed mapping",
    )
    .await;
    let proposed_mapping = seed_mapping(
        &db,
        seeded.tenant,
        seeded.project,
        proposed_claim,
        "C2",
        "S2",
    )
    .await;
    // An accepted mapping in another project.
    let (other_claim, other_mapping) = seed_accepted_mapping(
        &db,
        seeded.tenant,
        other_project,
        other_version_id,
        seeded.user,
        "Other project mapping",
        "C3",
        "S3",
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (spec, _) = spec_create_or_get_tx(
        &mut tx,
        tenant,
        &new_analysis_spec(seeded.project, version_id, input_document_id),
    )
    .await
    .expect("create the spec");
    let context = manifest_context_tx(&mut tx, tenant, &spec)
        .await
        .expect("manifest context");
    assert_eq!(
        context.terminology,
        vec![expected_entry(mapping_id, claim_id, "C1", "S1")],
        "only the project's accepted mapping is pinned"
    );
    assert!(
        !context
            .terminology
            .iter()
            .any(|entry| entry["mapping_id"] == json!(proposed_mapping)
                || entry["claim_id"] == json!(other_claim)
                || entry["mapping_id"] == json!(other_mapping)),
        "non-accepted claims and other projects are excluded: {:?}",
        context.terminology
    );

    let (input_hashes, rights, approvals) = manifest_inputs_tx(&mut tx, tenant, &spec)
        .await
        .expect("manifest inputs");
    let parts = ManifestParts {
        input_hashes,
        rights,
        approvals,
        executor_kind: "in_process".to_owned(),
        engine: "conveyor-scientific".to_owned(),
        engine_version: "0.1.0".to_owned(),
        seed: None,
        tools: Vec::new(),
        result_hash: "bb".repeat(32),
        environment: Value::Null,
    };
    let first = build_manifest_with_context(&spec, &parts, &context);
    assert_eq!(first["terminology"], json!(context.terminology));
    let first_hash = analysis_manifest_hash(&first);

    // Adding a second accepted mapping to the same project changes the manifest hash.
    let (second_claim, second_mapping) = seed_accepted_mapping(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        seeded.user,
        "ICD-11 C4 maps to SNOMED S4",
        "C4",
        "S4",
    )
    .await;
    let updated = manifest_context_tx(&mut tx, tenant, &spec)
        .await
        .expect("updated manifest context");
    assert_eq!(
        updated.terminology,
        vec![
            expected_entry(mapping_id, claim_id, "C1", "S1"),
            expected_entry(second_mapping, second_claim, "C4", "S4"),
        ],
        "entries are ordered by mapping id"
    );
    let second = build_manifest_with_context(&spec, &parts, &updated);
    assert_ne!(
        analysis_manifest_hash(&second),
        first_hash,
        "an added accepted mapping changes the manifest hash"
    );
    assert_eq!(
        analysis_manifest_hash(&second),
        analysis_manifest_hash(&build_manifest_with_context(&spec, &parts, &updated)),
        "the manifest hash is deterministic"
    );
    let _ = tx.rollback().await;
}

/// R17-C — an output manifest pins only the project's accepted mappings; adding an accepted
/// mapping changes the output manifest hash.
#[tokio::test]
async fn output_manifest_pins_project_accepted_mappings() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r17-output-manifest").await;
    let tenant = tenant_of(&seeded);
    let (_, version_id) = seed_protocol_version(
        &db,
        seeded.tenant,
        seeded.project,
        seeded.user,
        "r17-output-main",
    )
    .await;
    let other_project = seed_other_project(&db, &seeded, "r17-output-other").await;
    let (_, other_version_id) = seed_protocol_version(
        &db,
        seeded.tenant,
        other_project,
        seeded.user,
        "r17-output-other",
    )
    .await;

    let (claim_id, mapping_id) = seed_accepted_mapping(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        seeded.user,
        "ICD-11 C1 maps to SNOMED S1",
        "C1",
        "S1",
    )
    .await;
    let proposed_claim = seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "mapping",
        "proposed",
        "Proposed mapping",
    )
    .await;
    let proposed_mapping = seed_mapping(
        &db,
        seeded.tenant,
        seeded.project,
        proposed_claim,
        "C2",
        "S2",
    )
    .await;
    let (other_claim, other_mapping) = seed_accepted_mapping(
        &db,
        seeded.tenant,
        other_project,
        other_version_id,
        seeded.user,
        "Other project mapping",
        "C3",
        "S3",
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
    let context = output_manifest_context_tx(&mut tx, tenant, &row)
        .await
        .expect("manifest context");
    assert_eq!(
        context.terminology,
        vec![expected_entry(mapping_id, claim_id, "C1", "S1")],
        "only the project's accepted mapping is pinned"
    );
    assert!(
        !context
            .terminology
            .iter()
            .any(|entry| entry["mapping_id"] == json!(proposed_mapping)
                || entry["claim_id"] == json!(other_claim)
                || entry["mapping_id"] == json!(other_mapping)),
        "non-accepted claims and other projects are excluded: {:?}",
        context.terminology
    );

    let documents = json!({
        "json": {"content_hash": "aa".repeat(32)},
        "html": {"content_hash": "bb".repeat(32)},
        "csv": {"content_hash": "cc".repeat(32)},
    });
    let first =
        build_output_manifest_with_context(&row, &documents, &"aa".repeat(32), &[], &context);
    assert_eq!(first["terminology"], json!(context.terminology));
    // R18.1: the manifest carries the §4.6 environment block and executor identity.
    assert_eq!(first["environment"]["engine"], json!("conveyor-actions"));
    assert!(
        !first["environment"]["os"].as_str().unwrap_or("").is_empty(),
        "the environment names the OS: {}",
        first["environment"]
    );
    assert_eq!(first["environment"]["blas"], json!("none"));
    assert_eq!(
        first["environment"]["validation_suite"],
        json!("research.output_verify")
    );
    assert_eq!(first["executor"], json!("in_process"));
    assert!(
        first["engine"]["version"].is_string(),
        "the output manifest pins the engine version: {}",
        first["engine"]
    );
    let first_hash = output_manifest_hash(&first);

    // Adding a second accepted mapping to the same project changes the manifest hash.
    let (second_claim, second_mapping) = seed_accepted_mapping(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        seeded.user,
        "ICD-11 C4 maps to SNOMED S4",
        "C4",
        "S4",
    )
    .await;
    let updated = output_manifest_context_tx(&mut tx, tenant, &row)
        .await
        .expect("updated manifest context");
    assert_eq!(
        updated.terminology,
        vec![
            expected_entry(mapping_id, claim_id, "C1", "S1"),
            expected_entry(second_mapping, second_claim, "C4", "S4"),
        ],
        "entries are ordered by mapping id"
    );
    let second =
        build_output_manifest_with_context(&row, &documents, &"aa".repeat(32), &[], &updated);
    assert_ne!(
        output_manifest_hash(&second),
        first_hash,
        "an added accepted mapping changes the manifest hash"
    );
    let _ = tx.rollback().await;
}

/// R17-C — `snapshot_verify_tx` accepts a fresh analysis run whose manifest pins the project's
/// accepted mappings and reports a terminology issue when the accepted mappings drift.
#[tokio::test]
async fn analysis_verify_reports_terminology_drift() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r17-analysis-verify").await;
    let tenant = tenant_of(&seeded);
    let (_, version_id) = seed_protocol_version(
        &db,
        seeded.tenant,
        seeded.project,
        seeded.user,
        "r17-analysis-verify",
    )
    .await;
    let input_document_id =
        seed_input_document(&db, seeded.tenant, seeded.project, "r17-analysis-verify").await;
    let (claim_id, mapping_id) = seed_accepted_mapping(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        seeded.user,
        "ICD-11 C1 maps to SNOMED S1",
        "C1",
        "S1",
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (spec, _) = spec_create_or_get_tx(
        &mut tx,
        tenant,
        &new_analysis_spec(seeded.project, version_id, input_document_id),
    )
    .await
    .expect("create the spec");
    let context = manifest_context_tx(&mut tx, tenant, &spec)
        .await
        .expect("manifest context");
    assert_eq!(
        context.terminology,
        vec![expected_entry(mapping_id, claim_id, "C1", "S1")]
    );
    let (input_hashes, rights, approvals) = manifest_inputs_tx(&mut tx, tenant, &spec)
        .await
        .expect("manifest inputs");
    let (document_id, result_hash) = store_result_document(
        &mut tx,
        tenant,
        seeded.project,
        &json!({"pooled_effect": 0.2}),
    )
    .await;
    let manifest = build_manifest_with_context(
        &spec,
        &ManifestParts {
            input_hashes,
            rights,
            approvals,
            executor_kind: "in_process".to_owned(),
            engine: "conveyor-scientific".to_owned(),
            engine_version: "0.1.0".to_owned(),
            seed: None,
            tools: Vec::new(),
            result_hash: result_hash.clone(),
            environment: Value::Null,
        },
        &context,
    );
    let manifest_digest = analysis_manifest_hash(&manifest);
    let run = run_insert_tx(
        &mut tx,
        tenant,
        &NewAnalysisRun {
            spec_id: spec.id,
            executor_kind: "in_process".to_owned(),
            engine: "conveyor-scientific".to_owned(),
            engine_version: "0.1.0".to_owned(),
            seed: None,
            tolerances: spec.tolerance.clone(),
            invocation_ids: Vec::new(),
            result_document_id: document_id,
            result_hash,
            manifest,
            manifest_hash: manifest_digest,
            created_by: None,
        },
    )
    .await
    .expect("insert the run");

    let clean = snapshot_verify_tx(&mut tx, tenant, run.id)
        .await
        .expect("verify the clean run");
    assert!(
        clean.issues.is_empty(),
        "a fresh run verifies cleanly: {:?}",
        clean.issues
    );

    // Drift: a new accepted mapping enters the project after the run was recorded.
    let _ = seed_accepted_mapping(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        seeded.user,
        "Late accepted mapping",
        "C9",
        "S9",
    )
    .await;
    let drifted = snapshot_verify_tx(&mut tx, tenant, run.id)
        .await
        .expect("verify the drifted run");
    assert!(
        drifted
            .issues
            .iter()
            .any(|issue| issue.item == "terminology"),
        "drift in the accepted mappings is reported: {:?}",
        drifted.issues
    );
    let _ = tx.rollback().await;
}

/// R17-C — `verify_output_tx` accepts a fresh compiled output whose manifest pins the project's
/// accepted mappings and reports a terminology mismatch when the accepted mappings drift.
#[tokio::test]
async fn output_verify_reports_terminology_drift() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r17-output-verify").await;
    let tenant = tenant_of(&seeded);
    let (_, version_id) = seed_protocol_version(
        &db,
        seeded.tenant,
        seeded.project,
        seeded.user,
        "r17-output-verify",
    )
    .await;
    let (claim_id, mapping_id) = seed_accepted_mapping(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        seeded.user,
        "ICD-11 C1 maps to SNOMED S1",
        "C1",
        "S1",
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
    let compiled = compile_output_tx(&mut tx, tenant, seeded.project, row.id).await;
    assert_eq!(
        compiled.manifest["terminology"],
        json!(vec![expected_entry(mapping_id, claim_id, "C1", "S1")]),
        "the compiled manifest pins the accepted mapping"
    );

    let clean = verify_output_tx(&mut tx, tenant, row.id)
        .await
        .expect("verify the clean output");
    assert!(
        clean.verified,
        "a fresh output verifies cleanly: {:?}",
        clean.mismatches
    );
    assert!(clean.mismatches.is_empty());

    // Drift: a new accepted mapping enters the project after the output was compiled.
    let _ = seed_accepted_mapping(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        seeded.user,
        "Late accepted mapping",
        "C9",
        "S9",
    )
    .await;
    let drifted = verify_output_tx(&mut tx, tenant, row.id)
        .await
        .expect("verify the drifted output");
    assert!(!drifted.verified);
    assert!(
        drifted
            .mismatches
            .iter()
            .any(|mismatch| mismatch.contains("terminology")),
        "drift in the accepted mappings is reported: {:?}",
        drifted.mismatches
    );
    let _ = tx.rollback().await;
}
