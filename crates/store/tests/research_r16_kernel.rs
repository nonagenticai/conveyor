//! R16-A of the research capability (conveyor#3423): the kernel store work — profile vocabulary
//! validators, rights predicates, screening vocabulary and PRISMA identification union, mapping
//! metadata, per-industry job keys, output/evidence-snapshot verification, the declared-section
//! renderer and the pack/method map.
//!
//! `cargo test -p conveyor-store --test integration research_r16_kernel`.
//!
//! @verify=R16.1 profile vocabulary and schema validators, rights predicates and the pack/method
//! map hold the kernel's closed vocabularies.
//! @verify=R16.2 a screening decision and adjudication accept `uncertain`; `research.flow` counts
//! the union of assigned and search-run sources once.
//! @verify=R16.3 a mapping round-trips its effective interval, licence and display class and
//! refuses an inverted interval or an unknown class; a job key is unique per industry.
//! @verify=R16.4 `verify_output_tx` and `verify_evidence_snapshot_tx` report verified and mismatch;
//! the renderer honours the declared section order.

use crate::support;

use chrono::{TimeZone, Utc};
use conveyor_domain::TenantId;
use conveyor_domain::compare::content_hash;
use conveyor_store::begin_scoped;
use conveyor_store::document::{NewDocument, create_document_tx};
use conveyor_store::record::record_page::sha256_hex;
use conveyor_store::research_analysis::ANALYSIS_METHODS;
use conveyor_store::research_compat::{
    ResearchCompatStoreError, evidence_snapshot_create_tx, verify_evidence_snapshot_tx,
};
use conveyor_store::research_output::{
    NewCompiledOutput, NewResearchOutput, ResearchOutputStoreError, build_artifact_tx,
    build_output_manifest, compile_check_tx, create_publication_asset_tx, manifest_hash,
    mark_compiled_tx, output_approvals_tx, prepare_tx, render_csv, render_html, render_json,
    template_for_output_tx, verify_output_tx,
};
use conveyor_store::research_pack::{RESEARCH_PACK_KEYS, pack_for_method, research_pack_spec};
use conveyor_store::research_profile::{
    check_claim_kind, check_economic_model_inputs, check_interpretation_state,
    check_mapping_relation, check_mapping_vocabulary, check_screening_decision, check_source_kind,
    profile_rights_snapshot, validate_eligibility_fields, validate_outcome_fields,
    validate_question_fields,
};
use conveyor_store::research_rights::{merge_rights_snapshot, redistribute_allowed};
use conveyor_store::research_screening::{
    NewScreeningAssignment, NewScreeningDecision, assignment_assign_tx, decision_decide_tx, flow_tx,
};
use conveyor_store::research_terminology_mapping::{
    NewResearchMapping, ResearchMappingStoreError, mapping_get_tx, mapping_propose_tx,
};
use conveyor_store::seed_organisation::{
    ahtapol_hta_profile_definition, business_research_profile_definition,
    cs_research_profile_definition, legal_research_profile_definition,
};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

fn tenant_of(seeded: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seeded.tenant).expect("tenant")
}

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
    let approval_id = seed_approval(db, tenant, "research.protocol.lock").await;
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

async fn seed_seat(db: &support::TestDb, tenant: Uuid, title: &str, holder: Option<Uuid>) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO position
             (tenant_id, chain, scope_kind, holder_user_id, title)
         VALUES ($1, 'line', 'tenant', $2, $3)
         RETURNING id",
    )
    .bind(tenant)
    .bind(holder)
    .bind(title)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed seat")
}

async fn seed_source(db: &support::TestDb, tenant: Uuid, title: &str) -> Uuid {
    let hash = content_hash(&json!({"title": title}));
    sqlx::query_scalar(
        "INSERT INTO research_source (tenant_id, kind, title, content_hash)
         VALUES ($1, 'report', $2, $3) RETURNING id",
    )
    .bind(tenant)
    .bind(title)
    .bind(&hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed research source")
}

async fn seed_claim(
    db: &support::TestDb,
    tenant: Uuid,
    protocol_version_id: Uuid,
    user: Uuid,
    statement: &str,
) -> (Uuid, String) {
    let hash = content_hash(&json!({"statement": statement}));
    let approval_id = seed_approval(db, tenant, "research.claim.accept").await;
    let id: Uuid = sqlx::query_scalar(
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
    .expect("seed accepted claim");
    (id, hash)
}

async fn seed_observation(
    db: &support::TestDb,
    tenant: Uuid,
    protocol_version_id: Uuid,
    user: Uuid,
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
    let id: Uuid = sqlx::query_scalar(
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
    .expect("seed accepted observation");
    (id, hash)
}

async fn seed_analysis_run(
    db: &support::TestDb,
    tenant: Uuid,
    project: Uuid,
    protocol_version_id: Uuid,
    result: Value,
) -> Uuid {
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
    run_id
}

/// One compiled output driven through the store exactly as `research.output_compile` does.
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
    .expect("publication asset");
    mark_compiled_tx(
        &mut *tx,
        tenant,
        output_id,
        &NewCompiledOutput {
            documents,
            artifact_hash: json_hash.clone(),
            manifest,
            manifest_hash,
            governed_asset_id,
        },
    )
    .await
    .expect("mark compiled")
}

// ── pure kernel tests ─────────────────────────────────────────────────────────────────────

/// R16.1 — profile vocabulary and schema validators accept the seeded profiles' declarations
/// and refuse an out-of-vocabulary value; an absent schema/list accepts anything.
#[test]
fn profile_validator_helpers_hold_the_kernel_vocabularies() {
    let legal = legal_research_profile_definition();
    let business = business_research_profile_definition();
    let hta = ahtapol_hta_profile_definition();
    let cs = cs_research_profile_definition();
    let unconstrained = json!({});

    // Source kinds (union of the consumer vocabularies).
    assert!(check_source_kind(&legal, "case_law").is_ok());
    assert!(check_source_kind(&business, "market_report").is_ok());
    assert!(check_source_kind(&hta, "clinical_trial").is_ok());
    assert!(check_source_kind(&cs, "repo").is_ok());
    assert!(check_source_kind(&legal, "market_report").is_err());
    assert!(check_source_kind(&unconstrained, "anything").is_ok());
    assert!(check_source_kind(&json!({"source_kinds": "paper"}), "paper").is_err());

    // Claim kinds.
    assert!(check_claim_kind(&legal, "mapping").is_ok());
    assert!(check_claim_kind(&business, "mapping").is_err());
    assert!(check_claim_kind(&unconstrained, "mapping").is_ok());

    // Interpretation states.
    assert!(check_interpretation_state(&hta, "authoritative").is_ok());
    assert!(check_interpretation_state(&business, "authoritative").is_err());
    assert!(check_interpretation_state(&unconstrained, "authoritative").is_ok());

    // Question fields (direct field map shape).
    let valid_question = json!({
        "population": "adults",
        "intervention": "new treatment",
        "outcomes": ["mortality"]
    });
    assert!(validate_question_fields(&hta, &valid_question).is_ok());
    let missing = json!({"intervention": "new treatment", "outcomes": ["mortality"]});
    let refused = validate_question_fields(&hta, &missing);
    assert!(
        refused
            .as_ref()
            .is_err_and(|detail| detail.contains("population")),
        "a missing required field names the field: {refused:?}"
    );
    let mistyped = json!({
        "population": "adults",
        "intervention": "new treatment",
        "outcomes": "mortality"
    });
    assert!(validate_question_fields(&hta, &mistyped).is_err());
    // The wrapped `{fields, additional}` shape is accepted too.
    let wrapped = json!({
        "question": {
            "additional": false,
            "fields": {"population": {"type": "string", "required": true}}
        }
    });
    assert!(validate_question_fields(&wrapped, &json!({"population": "adults"})).is_ok());
    assert!(validate_question_fields(&wrapped, &json!({"population": "adults", "x": 1})).is_err());
    assert!(validate_question_fields(&unconstrained, &json!({"x": 1})).is_ok());

    // Eligibility and outcome schemas.
    assert!(
        validate_eligibility_fields(
            &legal,
            &json!({"include": ["studies"], "exclude": ["editorials"]})
        )
        .is_ok()
    );
    let refused = validate_eligibility_fields(&legal, &json!({"include": ["studies"]}));
    assert!(
        refused
            .as_ref()
            .is_err_and(|detail| detail.contains("exclude")),
        "a missing required eligibility field is named: {refused:?}"
    );
    assert!(validate_outcome_fields(&cs, &json!({"findings": ["accuracy"]})).is_ok());
    let refused = validate_outcome_fields(&cs, &json!({"limitations": []}));
    assert!(
        refused
            .as_ref()
            .is_err_and(|detail| detail.contains("findings")),
        "a missing required outcome field is named: {refused:?}"
    );
    assert!(validate_outcome_fields(&unconstrained, &json!({})).is_ok());

    // Mapping relation and vocabulary.
    assert!(check_mapping_relation(&legal, "exact").is_ok());
    assert!(check_mapping_relation(&legal, "identical").is_err());
    assert!(check_mapping_relation(&cs, "exact").is_ok());
    assert!(check_mapping_relation(&json!({"terminology_bindings": "x"}), "exact").is_err());
    assert!(check_mapping_vocabulary(&hta, "icd10").is_ok());
    assert!(check_mapping_vocabulary(&hta, "loinc").is_err());
    assert!(check_mapping_vocabulary(&legal, "loinc").is_ok());

    // Screening decision.
    assert!(check_screening_decision(&hta, "uncertain").is_ok());
    assert!(
        check_screening_decision(
            &json!({"screening": {"decisions": ["include"]}}),
            "uncertain"
        )
        .is_err()
    );
    assert!(check_screening_decision(&business, "uncertain").is_ok());
    assert!(
        check_screening_decision(&json!({"screening": {"decisions": "x"}}), "uncertain").is_err()
    );

    // Economic-model inputs.
    let complete = json!({
        "perspective": "payer",
        "time_horizon": 10,
        "discount_rate": 0.035,
        "cycle_length": 1
    });
    assert!(check_economic_model_inputs(&hta, &complete).is_ok());
    let incomplete = json!({
        "perspective": "payer",
        "time_horizon": 10,
        "discount_rate": 0.035
    });
    let refused = check_economic_model_inputs(&hta, &incomplete);
    assert!(
        refused
            .as_ref()
            .is_err_and(|detail| detail.contains("cycle_length")),
        "a missing required economic input is named: {refused:?}"
    );
    let mut nulled = complete.clone();
    nulled["cycle_length"] = Value::Null;
    assert!(check_economic_model_inputs(&hta, &nulled).is_err());
    assert!(check_economic_model_inputs(&hta, &json!("x")).is_err());
    assert!(check_economic_model_inputs(&business, &json!({})).is_ok());
    assert!(
        check_economic_model_inputs(
            &json!({"economic_model": {"required": false, "inputs": ["x"]}}),
            &json!({})
        )
        .is_ok()
    );

    // Profile rights snapshot.
    let snapshot = profile_rights_snapshot(&hta);
    assert_eq!(snapshot["redistribute"], json!(false));
    assert_eq!(profile_rights_snapshot(&json!({"rights": "x"})), json!({}));
    assert_eq!(profile_rights_snapshot(&json!({})), json!({}));
}

/// R16.1 — rights predicates: redistribution is explicit-denial only and a merged snapshot lets
/// the snapshot's keys win over the defaults.
#[test]
fn rights_redistribute_and_merge_helpers() {
    assert!(redistribute_allowed(&json!({})));
    assert!(redistribute_allowed(&json!({"redistribute": true})));
    assert!(!redistribute_allowed(&json!({"redistribute": false})));

    let defaults = json!({
        "default_display": "internal",
        "store": true,
        "export": true,
        "redistribute": false
    });
    let rights = json!({"export": false, "licence": "cc-by"});
    let merged = merge_rights_snapshot(&rights, &defaults);
    assert_eq!(merged["default_display"], json!("internal"));
    assert_eq!(merged["store"], json!(true));
    assert_eq!(merged["export"], json!(false), "the snapshot key wins");
    assert_eq!(merged["redistribute"], json!(false));
    assert_eq!(merged["licence"], json!("cc-by"));
    assert_eq!(merge_rights_snapshot(&json!("x"), &defaults), defaults);
    assert_eq!(merge_rights_snapshot(&rights, &json!("x")), rights);
    assert_eq!(
        merge_rights_snapshot(&json!([1]), &json!("x")),
        json!({}),
        "non-object inputs merge to an empty object"
    );
}

/// R16.1 — every analysis method resolves to a pack whose `provides.methods` names it; the
/// health-economics and appraisal schemas align with the profile schema keys.
#[test]
fn pack_for_method_covers_every_analysis_method() {
    for method in ANALYSIS_METHODS {
        let pack = pack_for_method(method).unwrap_or_else(|| panic!("{method} has a pack"));
        assert!(
            RESEARCH_PACK_KEYS.contains(&pack),
            "{method}: {pack} is a built-in pack"
        );
        let spec = research_pack_spec(pack).expect("the pack spec resolves");
        let methods = spec.definition["provides"]["methods"]
            .as_array()
            .expect("provides.methods is an array");
        assert!(
            methods.iter().any(|item| item.as_str() == Some(method)),
            "{pack} provides {method}"
        );
    }
    assert!(pack_for_method("no_such_method").is_none());
    assert!(
        pack_for_method("search_strategy").is_none(),
        "a non-analysis method has no analysis pack"
    );
    let health = research_pack_spec("health-economics").expect("health-economics");
    let schemas = health.definition["provides"]["schemas"]
        .as_array()
        .expect("schemas");
    assert!(
        schemas
            .iter()
            .any(|schema| schema.as_str() == Some("economic_model_inputs"))
    );
    let appraisal = research_pack_spec("appraisal").expect("appraisal");
    let schemas = appraisal.definition["provides"]["schemas"]
        .as_array()
        .expect("schemas");
    for key in ["rob", "grade", "agree", "applicability"] {
        assert!(
            schemas.iter().any(|schema| schema.as_str() == Some(key)),
            "the appraisal pack names the {key} profile schema"
        );
    }
}

/// R16.4 — the renderer honours a declared `sections` array in order with the template's headings
/// and labels, while a template without one keeps the canonical section order.
#[test]
fn render_html_honours_declared_sections_in_order() {
    let artifact = json!({
        "snapshot_hash": "aa",
        "protocol": {"content_hash": "bb"},
        "corpus": null,
        "observations": [
            {"id": "o1", "evidence_id": "e1", "subject": "s", "field": "f", "content_hash": "cc"}
        ],
        "claims": [
            {"id": "c1", "kind": "finding", "statement": "S", "assertion_basis": "evidence",
             "interpretation_state": null, "content_hash": "dd",
             "evidence": [{"evidence_id": "e1"}]}
        ],
        "analysis_runs": [
            {"method": "meta_analysis", "result_hash": "ee", "result": {"x": 1}}
        ]
    });
    let template = json!({
        "title": "Raport HTA",
        "locale": "pl",
        "sections": ["streszczenie", "metodyka", "wyniki", "dyskusja", "rekomendacje", "zrodla"],
        "headings": {
            "summary": "Streszczenie",
            "protocol": "Protokół",
            "corpus": "Korpus",
            "observations": "Obserwacje",
            "claims": "Twierdzenia",
            "analysis": "Analiza"
        },
        "labels": {
            "statement": "Twierdzenie",
            "kind": "Rodzaj",
            "basis": "Podstawa",
            "interpretation_state": "Stan interpretacji",
            "content_hash": "Hash treści"
        }
    });
    let html = render_html(&artifact, &template);
    let declared = [
        "streszczenie",
        "metodyka",
        "wyniki",
        "dyskusja",
        "rekomendacje",
        "zrodla",
    ];
    let positions: Vec<usize> = declared
        .iter()
        .map(|section| {
            html.find(&format!("<section id=\"{section}\">"))
                .unwrap_or_else(|| panic!("declared section {section} renders"))
        })
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "the declared sections render in order: {positions:?}"
    );
    for heading in [
        "Streszczenie",
        "Protokół",
        "Obserwacje",
        "Twierdzenia",
        "Analiza",
    ] {
        assert!(html.contains(heading), "the heading {heading} renders");
    }
    assert!(html.contains("Twierdzenie"), "the template labels render");
    assert!(
        html.contains("e1"),
        "the sources section renders the recorded evidence references"
    );

    // No `sections` array: the canonical order renders.
    let plain = json!({
        "title": "Report",
        "locale": "en",
        "headings": {"summary": "Summary", "claims": "Claims"}
    });
    let html = render_html(&artifact, &plain);
    let summary = html.find("<section id=\"summary\">").expect("summary");
    let protocol = html.find("<section id=\"protocol\">").expect("protocol");
    let observations = html
        .find("<section id=\"observations\">")
        .expect("observations");
    let claims = html.find("<section id=\"claims\">").expect("claims");
    let analysis = html.find("<section id=\"analysis\">").expect("analysis");
    assert!(summary < protocol && protocol < observations && observations < claims);
    assert!(claims < analysis);
    assert!(!html.contains("<section id=\"streszczenie\">"));

    // Legacy `sections` object still overrides canonical headings.
    let legacy = json!({
        "title": "Raport",
        "language": "pl",
        "sections": {"summary": "Streszczenie", "claims": "Twierdzenia"}
    });
    let html = render_html(&artifact, &legacy);
    assert!(html.contains("Streszczenie"));
    assert!(html.contains("Twierdzenia"));
    assert!(html.contains("<section id=\"summary\">"));
    assert!(html.contains("lang=\"pl\""));
}

// ── database kernel tests ─────────────────────────────────────────────────────────────────

fn mapping_input(protocol_version_id: Uuid, project_id: Uuid) -> NewResearchMapping {
    NewResearchMapping {
        project_id,
        protocol_version_id,
        statement: "C1 maps to S1".to_owned(),
        assertion_basis: "evidence".to_owned(),
        basis_text: String::new(),
        supersedes_id: None,
        meta: json!({}),
        proposed_by: None,
        proposed_by_kind: "agent".to_owned(),
        from_vocabulary: "icd11".to_owned(),
        from_code: "C1".to_owned(),
        from_system: None,
        from_release: None,
        from_label: "source term".to_owned(),
        to_vocabulary: "snomed".to_owned(),
        to_code: "S1".to_owned(),
        to_system: None,
        to_release: None,
        to_label: "target term".to_owned(),
        relation: "exact".to_owned(),
        method: "expert_panel".to_owned(),
        confidence: 0.8,
        notes: String::new(),
        effective_from: None,
        effective_to: None,
        licence_class: None,
        display_class: None,
    }
}

/// R16.3 — a mapping round-trips its effective interval, licence and display class and refuses an
/// inverted interval or an unknown display class (store validation and database CHECK).
#[tokio::test]
async fn mapping_metadata_round_trips_and_invariants_hold() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r16-mapping").await;
    let tenant = tenant_of(&seeded);
    let version_id = seed_protocol_version(
        &db,
        seeded.tenant,
        seeded.project,
        seeded.user,
        "r16-mapping",
    )
    .await;
    let from = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    let to = Utc.with_ymd_and_hms(2026, 12, 31, 0, 0, 0).unwrap();

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let mut bad = mapping_input(version_id, seeded.project);
    bad.effective_from = Some(to);
    bad.effective_to = Some(from);
    assert!(matches!(
        mapping_propose_tx(&mut tx, tenant, &bad).await,
        Err(ResearchMappingStoreError::Invalid(_))
    ));
    let mut bad = mapping_input(version_id, seeded.project);
    bad.display_class = Some("secret".to_owned());
    assert!(matches!(
        mapping_propose_tx(&mut tx, tenant, &bad).await,
        Err(ResearchMappingStoreError::Invalid(_))
    ));

    let mut input = mapping_input(version_id, seeded.project);
    input.effective_from = Some(from);
    input.effective_to = Some(to);
    input.licence_class = Some(" cc-by ".to_owned());
    input.display_class = Some("internal".to_owned());
    let (claim, row) = mapping_propose_tx(&mut tx, tenant, &input)
        .await
        .expect("propose the mapping");
    assert_eq!(claim.kind, "mapping");
    assert_eq!(row.effective_from, Some(from));
    assert_eq!(row.effective_to, Some(to));
    assert_eq!(row.licence_class.as_deref(), Some("cc-by"));
    assert_eq!(row.display_class.as_deref(), Some("internal"));

    let view = mapping_get_tx(&mut tx, tenant, row.id)
        .await
        .expect("read the mapping");
    assert_eq!(view.effective_from, Some(from));
    assert_eq!(view.effective_to, Some(to));
    assert_eq!(view.licence_class.as_deref(), Some("cc-by"));
    assert_eq!(view.display_class.as_deref(), Some("internal"));
    tx.commit().await.expect("commit");

    // The database CHECKs refuse an unknown display class and an inverted interval.
    let claim_two: Uuid = sqlx::query_scalar(
        "INSERT INTO research_claim
             (tenant_id, protocol_version_id, kind, statement, assertion_basis, content_hash,
              state)
         VALUES ($1, $2, 'mapping', 'Second mapping', 'evidence', $3, 'proposed')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(version_id)
    .bind(content_hash(&json!({"second": true})))
    .fetch_one(&db.super_pool)
    .await
    .expect("second mapping claim");
    let bad_class = sqlx::query(
        "INSERT INTO research_terminology_mapping
             (tenant_id, project_id, claim_id, from_vocabulary, from_code, to_vocabulary,
              to_code, relation, method, confidence, display_class)
         VALUES ($1, $2, $3, 'icd11', 'C1', 'snomed', 'S1', 'exact', 'manual', 0.5, 'secret')",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(claim_two)
    .execute(&db.super_pool)
    .await;
    assert!(
        bad_class.is_err(),
        "the display_class CHECK refuses an unknown class"
    );

    let claim_three: Uuid = sqlx::query_scalar(
        "INSERT INTO research_claim
             (tenant_id, protocol_version_id, kind, statement, assertion_basis, content_hash,
              state)
         VALUES ($1, $2, 'mapping', 'Third mapping', 'evidence', $3, 'proposed')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(version_id)
    .bind(content_hash(&json!({"third": true})))
    .fetch_one(&db.super_pool)
    .await
    .expect("third mapping claim");
    let bad_range = sqlx::query(
        "INSERT INTO research_terminology_mapping
             (tenant_id, project_id, claim_id, from_vocabulary, from_code, to_vocabulary,
              to_code, relation, method, confidence, effective_from, effective_to)
         VALUES ($1, $2, $3, 'icd11', 'C1', 'snomed', 'S1', 'exact', 'manual', 0.5,
                 '2026-12-31T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(claim_three)
    .execute(&db.super_pool)
    .await;
    assert!(
        bad_range.is_err(),
        "the effective-range CHECK refuses an inverted interval"
    );
}

/// R16.2 — a screening decision and an adjudication accept `uncertain`; `research.flow` counts the
/// union of assigned sources and unassigned search-run sources once.
#[tokio::test]
async fn screening_uncertain_and_flow_prisma_union() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r16-screening").await;
    let tenant = tenant_of(&seeded);
    let user = seeded.user;
    let version_id =
        seed_protocol_version(&db, seeded.tenant, seeded.project, user, "r16-screening").await;
    let seat = seed_seat(&db, seeded.tenant, "Reviewer", Some(user)).await;
    let assigned_a = seed_source(&db, seeded.tenant, "Assigned A").await;
    let assigned_b = seed_source(&db, seeded.tenant, "Assigned B").await;
    let search_only = seed_source(&db, seeded.tenant, "Search only").await;

    // Two assignments (one will be decided `uncertain`); one search-run-only source.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let assignment = assignment_assign_tx(
        &mut tx,
        tenant,
        &NewScreeningAssignment {
            protocol_version_id: version_id,
            source_id: assigned_a,
            stage: "title_abstract".to_owned(),
            round_number: 1,
            reviewer_position_id: seat,
            assigned_by: Some(user),
        },
    )
    .await
    .expect("assign A");
    let decision = decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assignment.id,
            decision: "uncertain".to_owned(),
            reason_code: String::new(),
            rationale: "needs full text".to_owned(),
            decided_by_user_id: Some(user),
            decided_by_kind: "user".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await
    .expect("record the uncertain decision");
    assert_eq!(decision.decision, "uncertain");
    tx.commit().await.expect("commit decision");

    // Assign B too (no decision), and seed a search run naming A, the search-only source (twice)
    // and an id that resolves to no source of this tenant.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assignment_assign_tx(
        &mut tx,
        tenant,
        &NewScreeningAssignment {
            protocol_version_id: version_id,
            source_id: assigned_b,
            stage: "title_abstract".to_owned(),
            round_number: 1,
            reviewer_position_id: seat,
            assigned_by: Some(user),
        },
    )
    .await
    .expect("assign B");
    tx.commit().await.expect("commit assignment");

    let strategy_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_search_strategy
             (tenant_id, project_id, protocol_version_id, name, databases, queries)
         VALUES ($1, $2, $3, 'R16 strategy', '[\"openalex\"]'::jsonb,
                 '[{\"query\": \"telemonitoring\"}]'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(version_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed search strategy");
    let unknown_source = Uuid::now_v7();
    let results = json!([
        {
            "query": "telemonitoring",
            "hit_count": 5,
            "source_ids": [
                assigned_a.to_string(),
                search_only.to_string(),
                search_only.to_string()
            ]
        },
        {
            "query": "remote monitoring",
            "hit_count": 2,
            "source_ids": [unknown_source.to_string()]
        }
    ]);
    sqlx::query(
        "INSERT INTO research_search_run
             (tenant_id, project_id, protocol_version_id, strategy_id, status, results,
              hit_count, source_count, input_hash)
         VALUES ($1, $2, $3, $4, 'completed', $5, 7, 2, $6)",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(version_id)
    .bind(strategy_id)
    .bind(&results)
    .bind("aa".repeat(32))
    .execute(&db.super_pool)
    .await
    .expect("seed search run");

    // The adjudication CHECK also accepts `uncertain`: seed an open conflict directly, then
    // insert the adjudication through the runtime role.
    let conflict_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_screening_conflict
             (tenant_id, protocol_version_id, source_id, stage, round_number, status)
         VALUES ($1, $2, $3, 'title_abstract', 1, 'open')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(version_id)
    .bind(assigned_b)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed conflict");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let adjudicated = sqlx::query(
        "INSERT INTO research_screening_adjudication
             (tenant_id, conflict_id, decision, reason_code, rationale,
              adjudicator_position_id, decided_by_user_id)
         VALUES ($1, $2, 'uncertain', '', 'unclear from the abstract', $3, $4)",
    )
    .bind(seeded.tenant)
    .bind(conflict_id)
    .bind(seat)
    .bind(user)
    .execute(&mut *tx)
    .await;
    assert!(
        adjudicated.is_ok(),
        "the adjudication vocabulary accepts uncertain: {adjudicated:?}"
    );
    tx.commit().await.expect("commit adjudication");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope flow");
    let flow = flow_tx(&mut tx, tenant, version_id).await.expect("flow");
    assert_eq!(flow.counts["records_identified"], 3);
    assert_eq!(
        flow.counts["records_identified_search"], 2,
        "the assigned source and the unassigned search-run source are search identifications"
    );
    assert_eq!(
        flow.counts["records_identified_other"], 1,
        "the hand-assigned source with no search hit is an other identification"
    );
    assert_eq!(flow.counts["search_runs"], 1);
    assert_eq!(flow.counts["search_hits"], 7);
    assert_eq!(flow.counts["duplicates_removed"], 0);
    assert_eq!(flow.counts["records_screened"], 1);
    assert_eq!(flow.counts["not_yet_screened"], 2);
    assert_eq!(flow.counts["records_unsettled_title_abstract"], 1);
    let identified = flow.counts["records_identified"]
        .as_i64()
        .expect("identified");
    let removed = flow.counts["duplicates_removed"].as_i64().expect("removed");
    let screened = flow.counts["records_screened"].as_i64().expect("screened");
    let pending = flow.counts["not_yet_screened"].as_i64().expect("pending");
    assert_eq!(identified, removed + screened + pending);
    tx.commit().await.expect("commit flow");
}

/// R16.3 — the job key is unique per industry, not per tenant: the same key in two industries
/// inserts, the same key twice in one industry is refused, and the old tenant-wide constraint is
/// gone.
#[tokio::test]
async fn job_catalogue_key_is_unique_per_industry() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r16-jobs").await;
    let industry_a: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'industry_a', 'Industry A')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("industry a");
    let industry_b: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'industry_b', 'Industry B')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("industry b");

    let first: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
         VALUES ($1, 'researcher', $2, 'Researcher A') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(industry_a)
    .fetch_one(&db.super_pool)
    .await
    .expect("job in industry a");
    let second: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
         VALUES ($1, 'researcher', $2, 'Researcher B') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(industry_b)
    .fetch_one(&db.super_pool)
    .await
    .expect("the same job key is free in another industry");
    assert_ne!(first, second);

    let duplicate = sqlx::query(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
         VALUES ($1, 'researcher', $2, 'Duplicate')",
    )
    .bind(seeded.tenant)
    .bind(industry_a)
    .execute(&db.super_pool)
    .await;
    assert!(
        duplicate.is_err(),
        "the same job key twice in one industry is refused: {duplicate:?}"
    );

    let constraints: Vec<String> = sqlx::query_scalar(
        "SELECT conname::text FROM pg_constraint
          WHERE conrelid = 'job_catalogue'::regclass AND contype = 'u'",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("job_catalogue unique constraints");
    assert!(
        constraints
            .iter()
            .any(|name| name == "job_catalogue_industry_key_unique"),
        "the per-industry constraint exists: {constraints:?}"
    );
    assert!(
        !constraints
            .iter()
            .any(|name| name == "job_catalogue_tenant_key_key"),
        "the tenant-wide job key constraint is gone: {constraints:?}"
    );
}

/// R16.4 — `verify_output_tx` reports a compiled output verified, a missing output not found and
/// a tampered compiled document as a mismatch.
#[tokio::test]
async fn output_verify_reports_verified_and_mismatch() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r16-output").await;
    let tenant = tenant_of(&seeded);
    let version_id = seed_protocol_version(
        &db,
        seeded.tenant,
        seeded.project,
        seeded.user,
        "r16-output",
    )
    .await;
    let (claim_id, _) = seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "Telemonitoring lowers blood pressure.",
    )
    .await;
    let (observation_id, _) = seed_observation(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "intervention:telemonitoring",
    )
    .await;
    let run_id = seed_analysis_run(
        &db,
        seeded.tenant,
        seeded.project,
        version_id,
        json!({"pooled_effect": 0.2}),
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let (row, _) = prepare_tx(
        &mut tx,
        tenant,
        &NewResearchOutput {
            protocol_version_id: version_id,
            corpus_version_id: None,
            claim_ids: Some(vec![claim_id]),
            observation_ids: Some(vec![observation_id]),
            analysis_run_ids: Some(vec![run_id]),
            template_name: None,
            created_by: Some(seeded.user),
            created_by_kind: "user".to_owned(),
        },
    )
    .await
    .expect("prepare");
    let compiled = compile_output_tx(&mut tx, tenant, seeded.project, row.id).await;
    let artifact_hash = compiled.artifact_hash.clone().expect("artifact hash");
    let report = verify_output_tx(&mut tx, tenant, row.id)
        .await
        .expect("verify the compiled output");
    assert!(report.verified, "mismatches: {:?}", report.mismatches);
    assert_eq!(report.output_id, row.id);
    assert_eq!(report.artifact_hash, artifact_hash);
    assert_eq!(report.documents_verified, 3);
    assert!(report.mismatches.is_empty());
    let missing = verify_output_tx(&mut tx, tenant, Uuid::now_v7()).await;
    assert!(matches!(
        missing,
        Err(ResearchOutputStoreError::NotFound(_))
    ));
    let html_id = Uuid::parse_str(
        compiled.documents["html"]["document_id"]
            .as_str()
            .expect("html document id"),
    )
    .expect("parse html document id");
    tx.commit().await.expect("commit");

    // Tamper the compiled HTML document body: the re-hash disagrees with the recorded hash.
    sqlx::query("UPDATE document SET body = 'tampered' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant)
        .bind(html_id)
        .execute(&db.super_pool)
        .await
        .expect("tamper the html document");
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope verify");
    let report = verify_output_tx(&mut tx, tenant, row.id)
        .await
        .expect("verify the tampered output");
    assert!(!report.verified);
    assert_eq!(report.documents_verified, 2);
    assert_eq!(report.artifact_hash, artifact_hash);
    assert!(
        report
            .mismatches
            .iter()
            .any(|mismatch| mismatch.contains("document html")),
        "the mismatch names the tampered document: {:?}",
        report.mismatches
    );
    tx.commit().await.expect("commit verify");
}

/// R16.4 — `verify_evidence_snapshot_tx` reports a snapshot verified, a stored-hash mismatch and
/// a member-hash mismatch, and a missing snapshot as not found.
#[tokio::test]
async fn evidence_snapshot_verify_reports_verified_and_mismatch() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "research-r16-snapshot").await;
    let tenant = tenant_of(&seeded);
    let version_id = seed_protocol_version(
        &db,
        seeded.tenant,
        seeded.project,
        seeded.user,
        "r16-snapshot",
    )
    .await;
    let _ = seed_claim(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "Telemonitoring lowers blood pressure.",
    )
    .await;
    let _ = seed_observation(
        &db,
        seeded.tenant,
        version_id,
        seeded.user,
        "intervention:telemonitoring",
    )
    .await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let snapshot = evidence_snapshot_create_tx(
        &mut tx,
        tenant,
        version_id,
        Some("submission"),
        "user",
        Some(seeded.user),
    )
    .await
    .expect("create the snapshot");
    let report = verify_evidence_snapshot_tx(&mut tx, tenant, snapshot.id)
        .await
        .expect("verify the snapshot");
    assert!(report.verified, "mismatches: {:?}", report.mismatches);
    assert_eq!(report.snapshot_id, snapshot.id);
    assert!(report.mismatches.is_empty());
    let missing = verify_evidence_snapshot_tx(&mut tx, tenant, Uuid::now_v7()).await;
    assert!(matches!(
        missing,
        Err(ResearchCompatStoreError::NotFound(_))
    ));
    tx.commit().await.expect("commit");

    // A row whose stored hash disagrees with its manifest.
    let good_manifest = snapshot.manifest.clone();
    let bad_stored: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence_snapshot
             (tenant_id, protocol_version_id, manifest, content_hash, member_count,
              created_by_kind)
         VALUES ($1, $2, $3, $4, $5, 'user') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(version_id)
    .bind(&good_manifest)
    .bind("11".repeat(32))
    .bind(snapshot.member_count)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a snapshot with a wrong stored hash");

    // A manifest whose recorded observation hash disagrees with the live row (its own hash is
    // internally consistent).
    let mut tampered = good_manifest.clone();
    let observation = tampered["observations"]
        .as_array_mut()
        .and_then(|items| items.first_mut())
        .expect("the snapshot manifest carries an observation");
    observation["content_hash"] = json!("00".repeat(32));
    let tampered_hash = content_hash(&tampered);
    let bad_member: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence_snapshot
             (tenant_id, protocol_version_id, manifest, content_hash, member_count,
              created_by_kind)
         VALUES ($1, $2, $3, $4, $5, 'user') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(version_id)
    .bind(&tampered)
    .bind(&tampered_hash)
    .bind(snapshot.member_count)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a snapshot with a tampered member hash");

    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope verify");
    let stored = verify_evidence_snapshot_tx(&mut tx, tenant, bad_stored)
        .await
        .expect("verify the wrong stored hash");
    assert!(!stored.verified);
    assert!(
        stored
            .mismatches
            .iter()
            .any(|mismatch| mismatch.contains("snapshot hash")),
        "the mismatch names the snapshot hash: {:?}",
        stored.mismatches
    );
    let member = verify_evidence_snapshot_tx(&mut tx, tenant, bad_member)
        .await
        .expect("verify the tampered member");
    assert!(!member.verified);
    assert!(
        member
            .mismatches
            .iter()
            .any(|mismatch| mismatch.contains("observations")),
        "the mismatch names the tampered member: {:?}",
        member.mismatches
    );
    tx.commit().await.expect("commit verify");
}
