//! R5 of the research capability (conveyor#3423): the content-addressed analysis
//! specification, the append-only analysis run, the canonical manifest and the snapshot
//! verifier.
//!
//! `cargo test -p conveyor-store --test integration research_analysis`.
//!
//! Fixtures and tampering run as the superuser (the positive control); the behaviour under
//! test — RLS visibility, the append-only refusals, the spec dedupe, the run and manifest
//! records, the snapshot verification — runs as `conveyor_runtime` in a tenant-scoped
//! transaction. The in-process statistics engine (`conveyor_scientific::stats`) and the
//! engine-invoked formal / Lean 4 methods are exercised at the action layer
//! (`crates/actions/src/research.rs`).
//!
//! @verify=R5.1 a run with identical spec inputs and parameters produces the same manifest
//! hash and result hash within the method tolerance.
//! @verify=R5.2 changing a parameter creates a new spec hash and a new run; the old run
//! remains readable and pinned.
//! @verify=R5.3 a result document whose hash does not match the manifest fails
//! `research.snapshot_verify`.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::document::{NewDocument, create_document_tx};
use conveyor_store::record::record_page::sha256_hex;
use conveyor_store::research_analysis::{
    ANALYSIS_METHODS, AnalysisInputRef, ManifestParts, NewAnalysisRun, NewAnalysisSpec,
    ResearchAnalysisStoreError, Tolerance, build_manifest, default_tolerance,
    diagnostic_decision_current_tx, diagnostic_decision_list_tx, diagnostic_decision_record_tx,
    input_hash_tx, manifest_hash, run_get_tx, run_insert_tx, run_list_tx, run_publishability_tx,
    snapshot_verify_tx, spec_canonical_hash, spec_create_or_get_tx, spec_get_tx,
    values_within_tolerance,
};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

/// A document with a fixed content hash (and an optional external URL), seeded as the
/// superuser.
async fn seed_document(
    db: &support::TestDb,
    tenant: Uuid,
    title: &str,
    hash: Option<&str>,
    external_ref: Option<&str>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash, external_ref)
         VALUES ($1, $2, $3, $4)
         RETURNING id",
    )
    .bind(tenant)
    .bind(title)
    .bind(hash)
    .bind(external_ref)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed document")
}

/// One meta-analysis parameter document (two studies, random effects, 95% confidence).
fn meta_parameters(effect_size: f64) -> Value {
    json!({
        "studies": [
            {"effect_size": effect_size, "standard_error": 0.10, "sample_size": 120},
            {"effect_size": 0.30, "standard_error": 0.12, "sample_size": 90}
        ],
        "method": "random",
        "confidence_level": 0.95
    })
}

/// One spec over a document input.
fn new_spec(project_id: Uuid, parameters: Value, document_id: Uuid) -> NewAnalysisSpec {
    NewAnalysisSpec {
        use_mode: None,
        project_id,
        protocol_version_id: None,
        method: "meta_analysis".to_owned(),
        estimand: "pooled standardised mean difference".to_owned(),
        parameters,
        inputs: vec![AnalysisInputRef {
            kind: "document".to_owned(),
            id: document_id,
        }],
        tolerance: default_tolerance("meta_analysis"),
        created_by: None,
    }
}

/// Store one hash-pinned result document as the runtime role and return its id.
async fn store_result_document(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    result: &Value,
) -> (Uuid, String) {
    let body = serde_json::to_string(result).expect("serialise the result");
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
    .expect("store the result document");
    (id, hash)
}

/// Build and store one run of `spec` over `result`.
async fn store_run(
    conn: &mut PgConnection,
    tenant: TenantId,
    project_id: Uuid,
    spec: &conveyor_store::research_analysis::ResearchAnalysisSpecRow,
    result: &Value,
) -> conveyor_store::research_analysis::ResearchAnalysisRunRow {
    let (input_hashes, rights, approvals) =
        conveyor_store::research_analysis::manifest_inputs_tx(&mut *conn, tenant, spec)
            .await
            .expect("manifest inputs");
    let (document_id, result_hash) =
        store_result_document(&mut *conn, tenant, project_id, result).await;
    let manifest = build_manifest(
        spec,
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
    );
    let manifest_hash = manifest_hash(&manifest);
    run_insert_tx(
        &mut *conn,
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
            manifest_hash,
            created_by: None,
        },
    )
    .await
    .expect("insert the run")
}

/// One fixed deterministic statistics result (the shape `run_in_process_stats` produces).
fn meta_result() -> Value {
    json!({
        "pooled_effect": 0.2,
        "pooled_se": 0.078,
        "ci_lower": 0.047,
        "ci_upper": 0.353,
        "heterogeneity_q": 1.234,
        "heterogeneity_i_squared": 18.9,
        "confidence_level": 0.95,
        "method": "random",
        "study_weights": [0.6, 0.4]
    })
}

/// R5.1 — a run with identical spec inputs and parameters produces the same manifest hash
/// and result hash within the method tolerance.
#[tokio::test]
async fn identical_spec_and_inputs_reproduce_the_manifest_and_result_hash() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-analysis-r51").await;
    let tenant = tenant_of(&seeded);
    let input_hash = "ab".repeat(32);
    let document_id =
        seed_document(&db, seeded.tenant, "Trial report", Some(&input_hash), None).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (spec, created) = spec_create_or_get_tx(
        &mut tx,
        tenant,
        &new_spec(seeded.project, meta_parameters(0.2), document_id),
    )
    .await
    .expect("create the spec");
    assert!(created, "the first call creates the spec");
    // The same content in the same project resolves to the same row.
    let (again, created_again) = spec_create_or_get_tx(
        &mut tx,
        tenant,
        &new_spec(seeded.project, meta_parameters(0.2), document_id),
    )
    .await
    .expect("resolve the spec");
    assert!(
        !created_again,
        "identical content does not create a second spec"
    );
    assert_eq!(spec.id, again.id);
    assert_eq!(spec.canonical_hash, again.canonical_hash);

    let result_a = store_run(&mut tx, tenant, seeded.project, &spec, &meta_result()).await;
    let result_b = store_run(&mut tx, tenant, seeded.project, &spec, &meta_result()).await;
    assert_eq!(
        result_a.result_hash, result_b.result_hash,
        "a re-run of the same spec produces the same result hash"
    );
    assert_eq!(
        result_a.manifest_hash, result_b.manifest_hash,
        "the manifest hash excludes the run id and timestamps"
    );
    assert_eq!(
        result_a.manifest, result_b.manifest,
        "the two manifests are identical"
    );
    assert_ne!(
        result_a.id, result_b.id,
        "a re-run is a new append-only row"
    );
    let tolerance: Tolerance = serde_json::from_value(spec.tolerance.clone()).expect("tolerance");
    let mut jittered = meta_result();
    // Within the method tolerance: a tiny numerical difference is still the same result.
    jittered["pooled_effect"] = json!(0.2 + 1e-13);
    assert!(
        values_within_tolerance(&meta_result(), &jittered, &tolerance),
        "a difference inside the relative tolerance agrees"
    );
    assert!(
        !values_within_tolerance(&meta_result(), &json!({"pooled_effect": 0.25}), &tolerance),
        "a difference outside the tolerance disagrees"
    );
    tx.commit().await.expect("commit");
}

/// R5.2 — changing a parameter creates a new spec hash and a new run; the old run remains
/// readable and pinned.
#[tokio::test]
async fn changing_a_parameter_creates_a_new_spec_and_run_and_the_old_run_stays_pinned() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-analysis-r52").await;
    let tenant = tenant_of(&seeded);
    let document_id = seed_document(
        &db,
        seeded.tenant,
        "Trial report",
        Some(&"cd".repeat(32)),
        None,
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (spec_a, _) = spec_create_or_get_tx(
        &mut tx,
        tenant,
        &new_spec(seeded.project, meta_parameters(0.2), document_id),
    )
    .await
    .expect("spec a");
    let run_a = store_run(&mut tx, tenant, seeded.project, &spec_a, &meta_result()).await;

    let (spec_b, created) = spec_create_or_get_tx(
        &mut tx,
        tenant,
        &new_spec(seeded.project, meta_parameters(0.25), document_id),
    )
    .await
    .expect("spec b");
    assert!(created, "a changed parameter is a new spec");
    assert_ne!(spec_a.id, spec_b.id);
    assert_ne!(
        spec_a.canonical_hash, spec_b.canonical_hash,
        "the canonical hash covers the parameters"
    );
    let mut changed_result = meta_result();
    changed_result["pooled_effect"] = json!(0.25);
    let run_b = store_run(&mut tx, tenant, seeded.project, &spec_b, &changed_result).await;
    assert_ne!(run_a.manifest_hash, run_b.manifest_hash);

    // The old run, its spec and its result document remain readable and unchanged.
    let old_run = run_get_tx(&mut tx, tenant, run_a.id)
        .await
        .expect("read the old run")
        .expect("the old run exists");
    assert_eq!(old_run.manifest, run_a.manifest);
    assert_eq!(old_run.result_hash, run_a.result_hash);
    let old_spec = spec_get_tx(&mut tx, tenant, spec_a.id)
        .await
        .expect("read the old spec")
        .expect("the old spec exists");
    assert_eq!(old_spec.canonical_hash, spec_a.canonical_hash);
    let runs = run_list_tx(&mut tx, tenant, Some(seeded.project), Some(spec_a.id), 10)
        .await
        .expect("list the old spec's runs");
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].id, run_a.id);
    tx.commit().await.expect("commit");
}

/// R5.3 — a result document whose hash does not match the manifest fails the snapshot
/// verification; a clean snapshot verifies and lists the external inputs to re-fetch.
#[tokio::test]
async fn a_tampered_result_or_input_hash_fails_snapshot_verification() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-analysis-r53").await;
    let tenant = tenant_of(&seeded);
    let input_hash = "ef".repeat(32);
    let document_id = seed_document(
        &db,
        seeded.tenant,
        "Captured guideline page",
        Some(&input_hash),
        Some("https://example.org/guideline"),
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (spec, _) = spec_create_or_get_tx(
        &mut tx,
        tenant,
        &new_spec(seeded.project, meta_parameters(0.2), document_id),
    )
    .await
    .expect("spec");
    let run = store_run(&mut tx, tenant, seeded.project, &spec, &meta_result()).await;

    // Clean: no issue, and the externally sourced input is named for re-fetch.
    let clean = snapshot_verify_tx(&mut tx, tenant, run.id)
        .await
        .expect("verify the clean snapshot");
    assert!(
        clean.issues.is_empty(),
        "clean snapshot: {:?}",
        clean.issues
    );
    assert_eq!(clean.external_inputs.len(), 1);
    assert_eq!(
        clean.external_inputs[0].url,
        "https://example.org/guideline"
    );
    assert_eq!(clean.external_inputs[0].recorded_hash, input_hash);
    assert_eq!(clean.run.id, run.id);
    tx.commit().await.expect("commit");

    // Tamper the result document's content hash: the manifest expects the run's result hash.
    sqlx::query("UPDATE document SET content_hash = $1 WHERE id = $2")
        .bind("11".repeat(32))
        .bind(run.result_document_id)
        .execute(&db.super_pool)
        .await
        .expect("tamper the result document hash");
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope again");
    let tampered = snapshot_verify_tx(&mut tx, tenant, run.id)
        .await
        .expect("verify the tampered snapshot");
    assert!(
        tampered
            .issues
            .iter()
            .any(|issue| issue.item == "result_document.content_hash"),
        "a result document whose hash does not match the manifest fails: {:?}",
        tampered.issues
    );
    tx.rollback().await.expect("rollback");

    // Tamper the result body only: the recomputed body hash disagrees too.
    sqlx::query("UPDATE document SET content_hash = $1, body = $2 WHERE id = $3")
        .bind(&run.result_hash)
        .bind("{}")
        .bind(run.result_document_id)
        .execute(&db.super_pool)
        .await
        .expect("tamper the result document body");
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope again");
    let body_tampered = snapshot_verify_tx(&mut tx, tenant, run.id)
        .await
        .expect("verify the body-tampered snapshot");
    assert!(
        body_tampered
            .issues
            .iter()
            .any(|issue| issue.item == "result_document.body"),
        "a result body whose hash differs fails: {:?}",
        body_tampered.issues
    );
    tx.rollback().await.expect("rollback");

    // Tamper the input document: its current hash no longer matches the manifest input hash.
    sqlx::query("UPDATE document SET content_hash = $1 WHERE id = $2")
        .bind("22".repeat(32))
        .bind(document_id)
        .execute(&db.super_pool)
        .await
        .expect("tamper the input document");
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope again");
    let input_tampered = snapshot_verify_tx(&mut tx, tenant, run.id)
        .await
        .expect("verify the input-tampered snapshot");
    assert!(
        input_tampered
            .issues
            .iter()
            .any(|issue| issue.item == format!("input:document/{document_id}")),
        "a changed input hash fails: {:?}",
        input_tampered.issues
    );
    tx.rollback().await.expect("rollback");

    // A result document whose body is NULL cannot be hash-verified: the hash column alone is
    // not evidence the recorded result exists.
    sqlx::query("UPDATE document SET content_hash = $1, body = NULL WHERE id = $2")
        .bind(&run.result_hash)
        .bind(run.result_document_id)
        .execute(&db.super_pool)
        .await
        .expect("null the result document body");
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope again");
    let null_body = snapshot_verify_tx(&mut tx, tenant, run.id)
        .await
        .expect("verify the null-body snapshot");
    assert!(
        null_body.issues.iter().any(|issue| {
            issue.item == "result_document"
                && issue.expected == run.result_hash
                && issue.actual == "null body"
        }),
        "a result document with a NULL body fails: {:?}",
        null_body.issues
    );
    tx.rollback().await.expect("rollback");
}

/// R5 (schema) — both analysis tables carry ENABLE + FORCE RLS and the tenant_isolation
/// policy; both are append-only (the runtime cannot UPDATE or DELETE); and a spec refuses an
/// unknown method, an empty input list and an input with no pinned hash.
#[tokio::test]
async fn research_analysis_tables_force_rls_are_append_only_and_validate_inputs() {
    let db = support::TestDb::fresh().await;
    for table in ["research_analysis_spec", "research_analysis_run"] {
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

    let seeded = support::seed_tenant(&db.super_pool, "research-analysis-schema").await;
    let tenant = tenant_of(&seeded);
    let document_id = seed_document(
        &db,
        seeded.tenant,
        "Trial report",
        Some(&"ab".repeat(32)),
        None,
    )
    .await;
    let unhashed = seed_document(&db, seeded.tenant, "Pending upload", None, None).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let mut bad_method = new_spec(seeded.project, meta_parameters(0.2), document_id);
    bad_method.method = "regression".to_owned();
    assert!(matches!(
        spec_create_or_get_tx(&mut tx, tenant, &bad_method).await,
        Err(ResearchAnalysisStoreError::Invalid(_))
    ));
    let mut no_inputs = new_spec(seeded.project, meta_parameters(0.2), document_id);
    no_inputs.inputs.clear();
    assert!(matches!(
        spec_create_or_get_tx(&mut tx, tenant, &no_inputs).await,
        Err(ResearchAnalysisStoreError::Invalid(_))
    ));
    let unhashed_input = new_spec(seeded.project, meta_parameters(0.2), unhashed);
    assert!(matches!(
        spec_create_or_get_tx(&mut tx, tenant, &unhashed_input).await,
        Err(ResearchAnalysisStoreError::Invalid(_))
    ));
    assert!(matches!(
        input_hash_tx(
            &mut tx,
            tenant,
            &AnalysisInputRef {
                kind: "document".to_owned(),
                id: unhashed,
            },
        )
        .await,
        Err(ResearchAnalysisStoreError::Invalid(_))
    ));

    let (spec, _) = spec_create_or_get_tx(
        &mut tx,
        tenant,
        &new_spec(seeded.project, meta_parameters(0.2), document_id),
    )
    .await
    .expect("spec");
    let run = store_run(&mut tx, tenant, seeded.project, &spec, &meta_result()).await;

    tx.commit().await.expect("commit the spec and run");

    // Append-only: an UPDATE or DELETE as the runtime role is refused.
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope update");
    let spec_update = sqlx::query("UPDATE research_analysis_spec SET estimand = 'x' WHERE id = $1")
        .bind(spec.id)
        .execute(&mut *tx)
        .await;
    assert!(spec_update.is_err(), "an analysis spec cannot be edited");
    let _ = tx.rollback().await;
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope delete");
    let run_delete = sqlx::query("DELETE FROM research_analysis_run WHERE id = $1")
        .bind(run.id)
        .execute(&mut *tx)
        .await;
    assert!(run_delete.is_err(), "an analysis run cannot be deleted");
    let _ = tx.rollback().await;

    // Cross-tenant: another tenant's scoped transaction sees neither the spec nor the run.
    let other = support::seed_tenant(&db.super_pool, "research-analysis-other").await;
    let other_tenant = TenantId::from_uuid(other.tenant).expect("other tenant");
    let mut other_tx = begin_scoped(&db.runtime, other_tenant)
        .await
        .expect("other scope");
    let hidden_spec = spec_get_tx(&mut other_tx, other_tenant, spec.id)
        .await
        .expect("read spec across tenants");
    assert!(
        hidden_spec.is_none(),
        "the spec is invisible across tenants"
    );
    let hidden_run = run_get_tx(&mut other_tx, other_tenant, run.id)
        .await
        .expect("read run across tenants");
    assert!(hidden_run.is_none(), "the run is invisible across tenants");
    other_tx
        .rollback()
        .await
        .expect("rollback the other tenant");
}

/// R5 (canonical) — the spec hash is stable and covers every content field; the manifest
/// hash is stable across identical parts and changes with the result or the inputs.
#[test]
fn spec_and_manifest_hashes_are_canonical() {
    let document_id = Uuid::from_u128(11);
    let inputs = vec![AnalysisInputRef {
        kind: "document".to_owned(),
        id: document_id,
    }];
    let parameters = meta_parameters(0.2);
    let tolerance = default_tolerance("meta_analysis");
    let hash_a = spec_canonical_hash(
        None,
        "meta_analysis",
        "exploratory",
        " pooled effect ",
        &parameters,
        &inputs,
        &tolerance,
    );
    let hash_b = spec_canonical_hash(
        None,
        "meta_analysis",
        "exploratory",
        "pooled effect",
        &parameters,
        &inputs,
        &tolerance,
    );
    assert_eq!(hash_a, hash_b, "the estimand is trimmed before hashing");
    let changed = spec_canonical_hash(
        None,
        "meta_analysis",
        "exploratory",
        "pooled effect",
        &meta_parameters(0.25),
        &inputs,
        &tolerance,
    );
    assert_ne!(hash_a, changed, "a changed parameter changes the spec hash");
    let changed_tolerance = Tolerance {
        relative: 1e-6,
        absolute: 1e-12,
    };
    let with_tolerance = spec_canonical_hash(
        None,
        "meta_analysis",
        "exploratory",
        "pooled effect",
        &parameters,
        &inputs,
        &changed_tolerance,
    );
    assert_ne!(
        hash_a, with_tolerance,
        "a changed tolerance changes the spec hash"
    );

    // The manifest hash is canonical: identical parts agree, and the result or an input
    // change moves it.
    let spec = conveyor_store::research_analysis::ResearchAnalysisSpecRow {
        id: Uuid::from_u128(1),
        project_id: Uuid::from_u128(2),
        protocol_version_id: None,
        method: "meta_analysis".to_owned(),
        use_mode: "exploratory".to_owned(),
        estimand: "pooled effect".to_owned(),
        parameters: parameters.clone(),
        inputs: json!([{"kind": "document", "id": document_id}]),
        tolerance: json!({"relative": 1e-9, "absolute": 1e-12}),
        canonical_hash: hash_a.clone(),
        created_by: None,
        created_at: chrono::Utc::now(),
    };
    let parts = ManifestParts {
        input_hashes: vec![json!({
            "kind": "document",
            "id": document_id,
            "hash": "aa".repeat(32),
        })],
        rights: Vec::new(),
        approvals: Vec::new(),
        executor_kind: "in_process".to_owned(),
        engine: "conveyor-scientific".to_owned(),
        engine_version: "0.1.0".to_owned(),
        seed: None,
        tools: Vec::new(),
        result_hash: "bb".repeat(32),
        environment: Value::Null,
    };
    let manifest_a = build_manifest(&spec, &parts);
    let manifest_b = build_manifest(&spec, &parts);
    assert_eq!(manifest_hash(&manifest_a), manifest_hash(&manifest_b));
    let mut changed_result = parts.clone();
    changed_result.result_hash = "cc".repeat(32);
    assert_ne!(
        manifest_hash(&manifest_a),
        manifest_hash(&build_manifest(&spec, &changed_result)),
        "a changed result hash changes the manifest hash"
    );
}

/// R13.3 — the wider engine vocabulary: the four R13-C methods are registered with the numeric
/// tolerance the stats engines carry; the formal / Lean 4 methods stay exact.
#[test]
fn analysis_methods_include_the_wider_engines_with_numeric_tolerance() {
    for method in [
        "diagnostic_accuracy",
        "decision_tree",
        "markov_cohort",
        "experiment",
    ] {
        assert!(
            ANALYSIS_METHODS.contains(&method),
            "{method} is a registered analysis method"
        );
        let tolerance = default_tolerance(method);
        assert!(
            tolerance.relative > 0.0 && tolerance.absolute > 0.0,
            "{method} has a numeric tolerance: {tolerance:?}"
        );
    }
    assert_eq!(ANALYSIS_METHODS.len(), 22);
    assert_eq!(default_tolerance("lean4_prove").relative, 0.0);
}

/// R14.2 — the three AHTAPol healthcare engines are in the closed method vocabulary and carry
/// a numeric tolerance (they return floats).
#[test]
fn analysis_methods_include_the_healthcare_engines_with_numeric_tolerance() {
    for method in ["cost_effectiveness", "budget_impact", "rate_meta"] {
        assert!(
            ANALYSIS_METHODS.contains(&method),
            "{method} is a registered analysis method"
        );
        let tolerance = default_tolerance(method);
        assert!(
            tolerance.relative > 0.0 && tolerance.absolute > 0.0,
            "{method} has a numeric tolerance: {tolerance:?}"
        );
    }
}

/// R15.1 — an analysis manifest carries the pinned context: protocol and profile versions,
/// source retrieval metadata and rights, proposal versions and supersession links; a rebuild
/// over unchanged rows reproduces the same manifest and hash.
#[tokio::test]
async fn analysis_manifest_context_carries_versions_sources_prompts_and_supersession() {
    use conveyor_store::research_analysis::{build_manifest_with_context, manifest_context_tx};

    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-analysis-r151").await;
    let tenant = tenant_of(&seeded);

    let protocol_definition = json!({"question": "Does the intervention work?"});
    let protocol_hash = conveyor_domain::compare::content_hash(&protocol_definition);
    let protocol_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol (tenant_id, key, title, project_id)
         VALUES ($1, 'r151-protocol', 'R151 protocol', $2) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed protocol");
    let version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol_version
             (tenant_id, protocol_id, version_no, definition, content_hash, status)
         VALUES ($1, $2, 1, $3, $4, 'draft') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(protocol_id)
    .bind(&protocol_definition)
    .bind(&protocol_hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed protocol version");

    let profile_definition = json!({"field": "hta"});
    let profile_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_profile (tenant_id, key, name)
         VALUES ($1, 'r151-profile', 'R151 profile') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed profile");
    let profile_version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_profile_version
             (tenant_id, profile_id, version_no, definition, content_hash, status,
              activated_by, activated_at)
         VALUES ($1, $2, 1, $3, $4, 'active', $5, now()) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(profile_id)
    .bind(&profile_definition)
    .bind(conveyor_domain::compare::content_hash(&profile_definition))
    .bind(seeded.user)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed profile version");
    sqlx::query(
        "INSERT INTO research_profile_pin (tenant_id, project_id, profile_version_id, pinned_by)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(profile_version_id)
    .bind(seeded.user)
    .execute(&db.super_pool)
    .await
    .expect("pin the profile");

    let source_hash = conveyor_domain::compare::content_hash(&json!({"title": "Trial report"}));
    let source_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_source (tenant_id, kind, title, content_hash, rights, origin)
         VALUES ($1, 'report', 'Trial report', $2, $3, $4) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(&source_hash)
    .bind(json!({"default_display": "internal", "export": true}))
    .bind(json!({"via": "test", "url": "https://example.org/trial"}))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed source");
    let evidence_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence
             (tenant_id, research_source_id, locator, content_hash, rights)
         VALUES ($1, $2, 'p. 4', $3, $4) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(source_id)
    .bind(&source_hash)
    .bind(json!({"default_display": "internal", "export": true}))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed evidence");
    let document_id =
        seed_document(&db, seeded.tenant, "Trial report", Some(&source_hash), None).await;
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
    .bind("ee".repeat(32))
    .execute(&db.super_pool)
    .await
    .expect("seed extraction proposal");

    // One observation that supersedes a prior observation row.
    let prior_observation: Uuid = sqlx::query_scalar(
        "INSERT INTO research_observation
             (tenant_id, protocol_version_id, evidence_id, subject, field, value, content_hash,
              state, proposed_by_kind)
         VALUES ($1, $2, $3, 'intervention:telemonitoring', 'effect', '1'::jsonb, $4,
                 'proposed', 'user')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(version_id)
    .bind(evidence_id)
    .bind("12".repeat(32))
    .fetch_one(&db.super_pool)
    .await
    .expect("seed prior observation");
    let observation_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_observation
             (tenant_id, protocol_version_id, evidence_id, subject, field, value, content_hash,
              state, proposed_by_kind, supersedes_id)
         VALUES ($1, $2, $3, 'intervention:telemonitoring', 'effect', '2'::jsonb, $4,
                 'proposed', 'user', $5)
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(version_id)
    .bind(evidence_id)
    .bind("34".repeat(32))
    .bind(prior_observation)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed superseding observation");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (spec, _) = spec_create_or_get_tx(
        &mut tx,
        tenant,
        &NewAnalysisSpec {
            use_mode: None,
            project_id: seeded.project,
            protocol_version_id: Some(version_id),
            method: "meta_analysis".to_owned(),
            estimand: "pooled effect".to_owned(),
            parameters: meta_parameters(0.2),
            inputs: vec![
                AnalysisInputRef {
                    kind: "research_evidence".to_owned(),
                    id: evidence_id,
                },
                AnalysisInputRef {
                    kind: "research_observation".to_owned(),
                    id: observation_id,
                },
            ],
            tolerance: default_tolerance("meta_analysis"),
            created_by: None,
        },
    )
    .await
    .expect("create the spec");
    let context = manifest_context_tx(&mut tx, tenant, &spec)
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
        Some(&json!(profile_version_id))
    );
    assert_eq!(context.sources.len(), 1, "one source retrieval entry");
    assert_eq!(context.sources[0]["source_id"], json!(source_id));
    assert_eq!(
        context.sources[0]["origin"]["url"],
        json!("https://example.org/trial")
    );
    assert!(
        context
            .prompts
            .iter()
            .any(|prompt| prompt["kind"] == "extraction_proposal"
                && prompt["model"] == "qwen-test"),
        "the extraction proposal's model and prompt version are recorded"
    );
    assert!(
        context
            .supersessions
            .iter()
            .any(|link| link["id"] == json!(observation_id)
                && link["supersedes_id"] == json!(prior_observation)),
        "the observation's supersession link is recorded"
    );

    let (input_hashes, rights, approvals) =
        conveyor_store::research_analysis::manifest_inputs_tx(&mut tx, tenant, &spec)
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
    let second = build_manifest_with_context(&spec, &parts, &context);
    assert_eq!(manifest_hash(&first), manifest_hash(&second));
    assert_eq!(first["protocol"]["version_id"], json!(version_id));
    assert_eq!(first["profile"]["version_id"], json!(profile_version_id));
    assert_eq!(first["sources"][0]["source_id"], json!(source_id));
    let _ = tx.rollback().await;
}

/// R18-A (README §4.6) — every analysis manifest records the run-time environment block, the
/// sealed corpus versions, the pinned profile's translation frame and each evidence input's
/// own rights snapshot; `snapshot_verify_tx` reports drift in corpus, translation and rights.
///
/// @verify=R18.1 an analysis manifest carries `environment`, `corpus` and `translation`, and
/// evidence rights are recorded for document-only evidence; snapshot verification is clean on
/// the recorded manifest and names the drift when the corpus or rights block disagrees.
#[tokio::test]
async fn r18_manifest_carries_environment_corpus_translation_and_evidence_rights() {
    use conveyor_store::research_analysis::{
        analysis_environment, build_manifest_with_context, manifest_context_tx,
        manifest_hash as analysis_manifest_hash, manifest_inputs_tx,
    };

    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-analysis-r18").await;
    let tenant = tenant_of(&seeded);

    // Pinned profile declaring two languages and a Polish default template.
    let profile_definition = json!({
        "languages": ["pl", "en"],
        "templates": {"default": {"locale": "pl"}}
    });
    let profile_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_profile (tenant_id, key, name)
         VALUES ($1, 'r18-profile', 'R18 profile') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed profile");
    let profile_version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_profile_version
             (tenant_id, profile_id, version_no, definition, content_hash, status,
              activated_by, activated_at)
         VALUES ($1, $2, 1, $3, $4, 'active', $5, now()) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(profile_id)
    .bind(&profile_definition)
    .bind(conveyor_domain::compare::content_hash(&profile_definition))
    .bind(seeded.user)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed profile version");
    sqlx::query(
        "INSERT INTO research_profile_pin (tenant_id, project_id, profile_version_id, pinned_by)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(profile_version_id)
    .bind(seeded.user)
    .execute(&db.super_pool)
    .await
    .expect("pin the profile");

    // One sealed corpus version.
    let corpus_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_corpus (tenant_id, key, title, project_id)
         VALUES ($1, 'r18-corpus', 'R18 corpus', $2) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed corpus");
    let corpus_hash = "c1".repeat(32);
    let corpus_version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_corpus_version
             (tenant_id, corpus_id, version_no, status, member_hashes, content_hash,
              sealed_by, sealed_at)
         VALUES ($1, $2, 1, 'sealed', '[]'::jsonb, $3, $4, now()) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(corpus_id)
    .bind(&corpus_hash)
    .bind(seeded.user)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed sealed corpus version");

    // One document-only evidence row (no research source) carrying its own rights snapshot.
    let evidence_hash = "e1".repeat(32);
    let document_id = seed_document(
        &db,
        seeded.tenant,
        "R18 evidence",
        Some(&evidence_hash),
        None,
    )
    .await;
    let evidence_rights = json!({"default_display": "internal", "export": false});
    let evidence_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence
             (tenant_id, document_id, locator, content_hash, rights)
         VALUES ($1, $2, 'p. 1', $3, $4) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(document_id)
    .bind(&evidence_hash)
    .bind(&evidence_rights)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed evidence");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (spec, _) = spec_create_or_get_tx(
        &mut tx,
        tenant,
        &NewAnalysisSpec {
            use_mode: None,
            project_id: seeded.project,
            protocol_version_id: None,
            method: "meta_analysis".to_owned(),
            estimand: "pooled effect".to_owned(),
            parameters: meta_parameters(0.2),
            inputs: vec![
                AnalysisInputRef {
                    kind: "research_evidence".to_owned(),
                    id: evidence_id,
                },
                AnalysisInputRef {
                    kind: "research_corpus_version".to_owned(),
                    id: corpus_version_id,
                },
            ],
            tolerance: default_tolerance("meta_analysis"),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("create spec");

    let (input_hashes, rights, approvals) = manifest_inputs_tx(&mut tx, tenant, &spec)
        .await
        .expect("manifest inputs");
    assert!(
        rights
            .iter()
            .any(|entry| entry["id"] == json!(evidence_id) && entry["rights"] == evidence_rights),
        "document-only evidence rights are recorded: {rights:?}"
    );
    let context = manifest_context_tx(&mut tx, tenant, &spec)
        .await
        .expect("manifest context");
    assert_eq!(
        context.corpus,
        vec![json!({
            "version_id": corpus_version_id,
            "version_no": 1,
            "content_hash": corpus_hash,
        })],
        "the sealed corpus version is pinned"
    );
    assert_eq!(
        context.translation,
        json!({"languages": ["pl", "en"], "template_locale": "pl"}),
        "the pinned profile's languages and default template locale are pinned"
    );

    let (result_document_id, result_hash) =
        store_result_document(&mut tx, tenant, seeded.project, &meta_result()).await;
    let environment =
        analysis_environment("in_process", "conveyor-scientific", &spec.tolerance, None);
    assert_eq!(environment["blas"], json!("none"));
    assert_eq!(
        environment["validation_suite"],
        json!("research.analysis_engines")
    );
    assert!(
        environment["os"].as_str().is_some_and(|os| !os.is_empty()),
        "the environment names the OS: {environment}"
    );
    let parts = ManifestParts {
        input_hashes: input_hashes.clone(),
        rights: rights.clone(),
        approvals: approvals.clone(),
        executor_kind: "in_process".to_owned(),
        engine: "conveyor-scientific".to_owned(),
        engine_version: "0.1.0".to_owned(),
        seed: None,
        tools: Vec::new(),
        result_hash: result_hash.clone(),
        environment: environment.clone(),
    };
    let manifest = build_manifest_with_context(&spec, &parts, &context);
    assert_eq!(manifest["environment"], environment);
    assert_eq!(manifest["corpus"], json!(context.corpus));
    assert_eq!(manifest["translation"], context.translation);
    let manifest_hash = analysis_manifest_hash(&manifest);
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
            result_document_id,
            result_hash: result_hash.clone(),
            manifest: manifest.clone(),
            manifest_hash: manifest_hash.clone(),
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("insert the run");
    let check = snapshot_verify_tx(&mut tx, tenant, run.id)
        .await
        .expect("verify the recorded manifest");
    assert!(
        check.issues.is_empty(),
        "clean snapshot: {:?}",
        check.issues
    );

    // A manifest whose corpus and rights blocks disagree with the rows reports both drifts.
    let mut drifted_context = context.clone();
    drifted_context.corpus.clear();
    let mut drifted_parts = parts.clone();
    drifted_parts.rights.clear();
    let drifted_manifest = build_manifest_with_context(&spec, &drifted_parts, &drifted_context);
    let drifted_hash = analysis_manifest_hash(&drifted_manifest);
    let drifted_run = run_insert_tx(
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
            result_document_id,
            result_hash,
            manifest: drifted_manifest,
            manifest_hash: drifted_hash,
            created_by: Some(seeded.user),
        },
    )
    .await
    .expect("insert the drifted run");
    let drifted = snapshot_verify_tx(&mut tx, tenant, drifted_run.id)
        .await
        .expect("verify the drifted manifest");
    for item in ["corpus", "rights"] {
        assert!(
            drifted.issues.iter().any(|issue| issue.item == item),
            "the {item} drift is reported: {:?}",
            drifted.issues
        );
    }
    tx.rollback().await.expect("roll back the read");
}

/// R20.3 — an exploratory run and a publication run without an accepted diagnostic decision
/// are refused; an accepted decision makes the publication run publishable; a rejected
/// decision refuses it and is terminal; decisions are append-only.
#[tokio::test]
async fn an_exploratory_or_unreviewed_run_cannot_be_published_and_rejection_is_terminal() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-analysis-r20c").await;
    let tenant = tenant_of(&seeded);
    let input_hash = "cd".repeat(32);
    let document_id =
        seed_document(&db, seeded.tenant, "Trial report", Some(&input_hash), None).await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");

    // Exploratory (the default): recorded as exploratory, never publishable.
    let (exploratory, _) = spec_create_or_get_tx(
        &mut tx,
        tenant,
        &new_spec(seeded.project, meta_parameters(0.2), document_id),
    )
    .await
    .expect("create exploratory spec");
    assert_eq!(exploratory.use_mode, "exploratory");
    let exploratory_run = store_run(
        &mut tx,
        tenant,
        seeded.project,
        &exploratory,
        &meta_result(),
    )
    .await;
    assert_eq!(exploratory_run.use_mode, "exploratory");
    let exploratory_check = run_publishability_tx(&mut tx, tenant, exploratory_run.id)
        .await
        .expect("publishability");
    assert!(!exploratory_check.publishable);
    assert_eq!(exploratory_check.refusal, Some("exploratory"));
    // An exploratory run refuses an unknown decision vocabulary too.
    let bad = diagnostic_decision_record_tx(
        &mut tx,
        tenant,
        exploratory_run.id,
        "approved",
        "",
        Some(seeded.user),
    )
    .await;
    assert!(matches!(bad, Err(ResearchAnalysisStoreError::Invalid(_))));

    // Publication spec: distinct spec hash from the exploratory spec.
    let mut publication_input = new_spec(seeded.project, meta_parameters(0.2), document_id);
    publication_input.use_mode = Some("publication".to_owned());
    let (publication, _) = spec_create_or_get_tx(&mut tx, tenant, &publication_input)
        .await
        .expect("create publication spec");
    assert_ne!(publication.id, exploratory.id);
    assert_eq!(publication.use_mode, "publication");
    let run = store_run(
        &mut tx,
        tenant,
        seeded.project,
        &publication,
        &meta_result(),
    )
    .await;
    assert_eq!(run.use_mode, "publication");

    let unreviewed = run_publishability_tx(&mut tx, tenant, run.id)
        .await
        .expect("publishability");
    assert!(!unreviewed.publishable);
    assert_eq!(unreviewed.decision, "unreviewed");
    assert_eq!(unreviewed.refusal, Some("unreviewed"));

    let accepted = diagnostic_decision_record_tx(
        &mut tx,
        tenant,
        run.id,
        "accepted",
        "checked the pooling",
        Some(seeded.user),
    )
    .await
    .expect("accept the run");
    assert_eq!(accepted.decision, "accepted");
    let current = diagnostic_decision_current_tx(&mut tx, tenant, run.id)
        .await
        .expect("current decision")
        .expect("a decision row");
    assert_eq!(current.id, accepted.id);
    let publishable = run_publishability_tx(&mut tx, tenant, run.id)
        .await
        .expect("publishability");
    assert!(publishable.publishable);
    assert_eq!(publishable.refusal, None);

    // A rejection refuses the run and is terminal for it.
    diagnostic_decision_record_tx(
        &mut tx,
        tenant,
        run.id,
        "rejected",
        "the pooled effect was misread",
        Some(seeded.user),
    )
    .await
    .expect("reject the run");
    let rejected = run_publishability_tx(&mut tx, tenant, run.id)
        .await
        .expect("publishability");
    assert!(!rejected.publishable);
    assert_eq!(rejected.decision, "rejected");
    assert_eq!(rejected.refusal, Some("rejected"));
    let flip = diagnostic_decision_record_tx(
        &mut tx,
        tenant,
        run.id,
        "accepted",
        "try again",
        Some(seeded.user),
    )
    .await;
    assert!(
        matches!(flip, Err(ResearchAnalysisStoreError::Invalid(_))),
        "a rejected decision is terminal for its run"
    );
    let history = diagnostic_decision_list_tx(&mut tx, tenant, run.id)
        .await
        .expect("decision history");
    assert_eq!(
        history.len(),
        2,
        "the decision rows are append-only history"
    );

    // Unknown run: not found.
    let missing = run_publishability_tx(&mut tx, tenant, Uuid::now_v7()).await;
    assert!(matches!(
        missing,
        Err(ResearchAnalysisStoreError::NotFound(_))
    ));
    tx.commit().await.expect("commit");

    // The decision table is append-only at the database.
    let update = sqlx::query("UPDATE research_diagnostic_decision SET decision = 'accepted'")
        .execute(&db.super_pool)
        .await;
    assert!(update.is_err(), "UPDATE on a decision row must be refused");
    let delete = sqlx::query("DELETE FROM research_diagnostic_decision")
        .execute(&db.super_pool)
        .await;
    assert!(delete.is_err(), "DELETE on a decision row must be refused");
}
