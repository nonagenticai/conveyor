//! R13-D (#3423) — profile schema enforcement on the two research tools: a project pinned to
//! a profile version whose definition declares extraction schemas and appraisal frameworks has
//! `research.extract_propose` and `research.appraise_draft` held to them.
//!
//! @verify=R13.4 an extraction proposal against a pinned profile's extraction schema is
//! refused (422) when a required field is missing, mistyped, undeclared or the schema key is
//! unknown; an appraisal draft is refused (422) when its framework is outside the pinned
//! profile's declared appraisal frameworks.

use crate::support;

use conveyor_domain::compare::content_hash;
use serde_json::{Value, json};
use uuid::Uuid;

const ALICE: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    project_id: Uuid,
    protocol_version_id: Uuid,
    document_id: Uuid,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        Fixture::new_for("business").await
    }

    async fn new_for(consumer: &str) -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        conveyor_store::seed_organisation::seed_research_activation(
            &pg.super_pool,
            "dev-a",
            consumer,
        )
        .await
        .expect("activate the research consumer");
        let project_key = format!("research-{consumer}");
        let project_id: Uuid =
            sqlx::query_scalar("SELECT id FROM project WHERE tenant_id = $1 AND key = $2")
                .bind(seeded.tenant_id)
                .bind(&project_key)
                .fetch_one(&pg.super_pool)
                .await
                .expect("the starter research project");
        let protocol_key = format!("research-{consumer}-protocol");
        let protocol_version_id: Uuid = sqlx::query_scalar(
            "SELECT v.id FROM research_protocol_version v
               JOIN research_protocol p ON p.tenant_id = v.tenant_id AND p.id = v.protocol_id
              WHERE v.tenant_id = $1 AND p.key = $2
              ORDER BY v.version_no ASC LIMIT 1",
        )
        .bind(seeded.tenant_id)
        .bind(&protocol_key)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the starter protocol version");
        let document_id: Uuid = sqlx::query_scalar(
            "INSERT INTO document (tenant_id, title, content_hash)
             VALUES ($1, 'Research report', $2) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind("f".repeat(64))
        .fetch_one(&pg.super_pool)
        .await
        .expect("seed document");
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            project_id,
            protocol_version_id,
            document_id,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, ALICE, input, None, None, None)
            .await
    }

    async fn extract(&self, schema_key: &str, fields: Value) -> (u16, Value) {
        self.invoke(
            "research.extract_propose",
            json!({
                "project_id": self.project_id,
                "protocol_version_id": self.protocol_version_id,
                "document_id": self.document_id,
                "schema_key": schema_key,
                "fields": fields,
            }),
        )
        .await
    }
}

/// R13.4 — extraction proposals are held to the pinned profile's extraction schema.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn extract_propose_enforces_the_pinned_profile_extraction_schema() {
    let fixture = Fixture::new().await;

    let (status, body) = fixture
        .extract("market_evidence", json!({"claim": "demand grew 12%"}))
        .await;
    assert_eq!(status, 201, "valid extraction: {body}");
    assert_eq!(output(&body)["schema_key"], json!("market_evidence"));

    let (status, body) = fixture
        .extract("market_evidence", json!({"metric": "growth"}))
        .await;
    assert_eq!(status, 422, "missing required field: {body}");

    let (status, body) = fixture
        .extract(
            "market_evidence",
            json!({"claim": "demand grew", "value": "twelve percent"}),
        )
        .await;
    assert_eq!(status, 422, "mistyped field: {body}");

    let (status, body) = fixture
        .extract(
            "market_evidence",
            json!({"claim": "demand grew", "undeclared": 1}),
        )
        .await;
    assert_eq!(status, 422, "undeclared field: {body}");

    let (status, body) = fixture
        .extract("unknown_schema", json!({"claim": "demand grew"}))
        .await;
    assert_eq!(status, 422, "unknown schema key: {body}");
    let _ = (&fixture.pg, &fixture.seeded);
}

/// R13.4 — an analysis spec's method must be one the pinned profile enables.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn analysis_spec_enforces_the_pinned_profile_enabled_methods() {
    let fixture = Fixture::new().await;

    let (status, body) = fixture
        .invoke(
            "research.analysis_spec",
            json!({
                "project_id": fixture.project_id,
                "method": "diagnostic_accuracy",
                "parameters": {"tp": 1, "fp": 0, "fn": 0, "tn": 1},
                "inputs": [{"kind": "document", "id": fixture.document_id}],
            }),
        )
        .await;
    assert_eq!(
        status, 422,
        "the business profile does not enable diagnostic_accuracy: {body}"
    );

    let (status, body) = fixture
        .invoke(
            "research.analysis_spec",
            json!({
                "project_id": fixture.project_id,
                "method": "experiment",
                "parameters": {
                    "control": {"n": 10, "mean": 1.0, "sd": 0.5},
                    "treatment": {"n": 10, "mean": 1.2, "sd": 0.5}
                },
                "inputs": [{"kind": "document", "id": fixture.document_id}],
            }),
        )
        .await;
    assert_eq!(status, 200, "experiment is enabled: {body}");
    let _ = (&fixture.pg, &fixture.seeded);
}

/// R13.4 — an appraisal draft's framework must be declared by the pinned profile.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn appraise_draft_enforces_the_pinned_profile_frameworks() {
    let fixture = Fixture::new().await;

    let (status, body) = fixture
        .invoke(
            "research.appraise_draft",
            json!({
                "project_id": fixture.project_id,
                "protocol_version_id": fixture.protocol_version_id,
                "target_kind": "document",
                "target_id": fixture.document_id,
                "framework": "rob",
                "judgements": {"randomisation": "low"},
            }),
        )
        .await;
    assert_eq!(
        status, 422,
        "the business profile declares applicability only: {body}"
    );

    let (status, body) = fixture
        .invoke(
            "research.appraise_draft",
            json!({
                "project_id": fixture.project_id,
                "protocol_version_id": fixture.protocol_version_id,
                "target_kind": "document",
                "target_id": fixture.document_id,
                "framework": "applicability",
                "judgements": {"relevance": "high", "confidence": "medium"},
            }),
        )
        .await;
    assert_eq!(status, 201, "a declared framework is accepted: {body}");
    assert_eq!(output(&body)["framework"], json!("applicability"));
    let _ = (&fixture.pg, &fixture.seeded);
}

/// Seed one compiled research output row directly, with artifact hash `content_hash(key)`.
async fn seed_compiled_output(fixture: &Fixture, key: &str) -> (Uuid, String) {
    let tenant = fixture.seeded.tenant_id;
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant)
    .bind(format!("Output artifact {key}"))
    .bind(content_hash(&json!({"artifact": key})))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed output document");
    let asset_id: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title)
         VALUES ($1, 'publication', $2, 'Published research output') RETURNING id",
    )
    .bind(tenant)
    .bind(key)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed governed asset");
    let snapshot = json!({"schema": "conveyor.research.output_snapshot/1", "key": key});
    let snapshot_hash = content_hash(&snapshot);
    let artifact_hash = content_hash(&json!({"artifact": key}));
    let documents = json!({
        "json": {"document_id": document_id, "content_hash": artifact_hash},
        "html": {"document_id": document_id, "content_hash": artifact_hash},
        "csv": {"document_id": document_id, "content_hash": artifact_hash},
    });
    let manifest = json!({
        "schema": "conveyor.research.output_manifest/1",
        "snapshot_hash": snapshot_hash,
        "artifact_hash": artifact_hash,
        "documents": {"json": artifact_hash, "html": artifact_hash, "csv": artifact_hash},
    });
    let manifest_hash = content_hash(&manifest);
    let output_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_output
             (tenant_id, project_id, protocol_version_id, snapshot, snapshot_hash,
              template_name, status, documents, artifact_hash, manifest, manifest_hash,
              governed_asset_id, created_by_kind)
         VALUES ($1, $2, $3, $4, $5, 'default', 'compiled', $6, $7, $8, $9, $10, 'user')
         RETURNING id",
    )
    .bind(tenant)
    .bind(fixture.project_id)
    .bind(fixture.protocol_version_id)
    .bind(&snapshot)
    .bind(&snapshot_hash)
    .bind(&documents)
    .bind(&artifact_hash)
    .bind(&manifest)
    .bind(&manifest_hash)
    .bind(asset_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed compiled output");
    (output_id, artifact_hash)
}

/// R15.3 — the AHTAPol profile enables `guideline-intelligence` and the
/// `guideline_extraction` schema; a claim's bilingual review fields are validated against the
/// pinned profile and recorded in meta; `research.output_signoff` opens one human-only
/// sign-off approval per declared role over the exact compiled artifact and
/// `research.output_publish` refuses until every role signed; the legal-governance sign-off
/// stays behind the vacant seat.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ahtapol_profile_signoff_gate_and_bilingual_fields() {
    let hta = conveyor_store::seed_organisation::ahtapol_hta_profile_definition();
    assert!(
        hta["enabled_packs"]
            .as_array()
            .expect("enabled_packs")
            .iter()
            .any(|pack| pack == "guideline-intelligence"),
        "the AHTAPol profile enables the guideline-intelligence pack"
    );
    assert!(
        hta["extraction"]["schemas"]
            .get("guideline_extraction")
            .is_some(),
        "the AHTAPol profile declares the guideline_extraction schema"
    );
    assert_eq!(
        hta["publication"]["signoff"],
        json!(["clinical", "economic", "legal_governance"])
    );

    let fixture = Fixture::new_for("ahtapol").await;

    // A claim language outside the pinned profile's vocabulary is refused; a declared one is
    // recorded in meta with its translation status.
    let (status, body) = fixture
        .invoke(
            "research.claim_propose",
            json!({
                "protocol_version_id": fixture.protocol_version_id,
                "kind": "finding",
                "statement": "Twierdzenie w obcym jezyku.",
                "assertion_basis": "expert_assertion",
                "basis_text": "domain expert",
                "language": "xx"
            }),
        )
        .await;
    assert_eq!(
        status, 422,
        "a language outside the pinned profile is refused: {body}"
    );
    let (status, body) = fixture
        .invoke(
            "research.claim_propose",
            json!({
                "protocol_version_id": fixture.protocol_version_id,
                "kind": "finding",
                "statement": "Twierdzenie.",
                "assertion_basis": "expert_assertion",
                "basis_text": "domain expert",
                "language": "PL",
                "translation_status": "human_translated"
            }),
        )
        .await;
    assert_eq!(status, 201, "a declared language is accepted: {body}");
    assert_eq!(output(&body)["meta"]["language"], "pl");
    assert_eq!(
        output(&body)["meta"]["translation_status"],
        "human_translated"
    );
    let (status, body) = fixture
        .invoke(
            "research.claim_propose",
            json!({
                "protocol_version_id": fixture.protocol_version_id,
                "kind": "finding",
                "statement": "Bad status.",
                "assertion_basis": "expert_assertion",
                "basis_text": "domain expert",
                "translation_status": "almost_done"
            }),
        )
        .await;
    assert_eq!(
        status, 422,
        "an unknown translation status is refused: {body}"
    );

    // A compiled output under the pinned AHTAPol profile needs three role sign-offs.
    let (output_id, artifact_hash) = seed_compiled_output(&fixture, "r153").await;
    let (status, body) = fixture
        .invoke("research.output_publish", json!({"output_id": output_id}))
        .await;
    assert_eq!(
        status, 409,
        "publication waits for the sign-off roles: {body}"
    );
    assert_eq!(body["type"], "research_signoff_missing", "{body}");
    assert!(body.to_string().contains("clinical"), "{body}");
    assert!(body.to_string().contains("economic"), "{body}");
    assert!(body.to_string().contains("legal_governance"), "{body}");

    // An undeclared role is refused; a declared role opens one idempotent pending approval.
    let (status, body) = fixture
        .invoke(
            "research.output_signoff",
            json!({"output_id": output_id, "role": "chief"}),
        )
        .await;
    assert_eq!(status, 422, "an undeclared role is refused: {body}");
    let (status, body) = fixture
        .invoke(
            "research.output_signoff",
            json!({"output_id": output_id, "role": "clinical"}),
        )
        .await;
    assert_eq!(status, 200, "a declared role opens a sign-off: {body}");
    let clinical_approval = output(&body)["approval_id"].clone();
    assert_eq!(output(&body)["status"], "pending");
    assert_eq!(output(&body)["gate"], "research.output.signoff");
    let (status, body) = fixture
        .invoke(
            "research.output_signoff",
            json!({"output_id": output_id, "role": "clinical"}),
        )
        .await;
    assert_eq!(
        status, 200,
        "a repeated sign-off request is idempotent: {body}"
    );
    assert_eq!(output(&body)["approval_id"], clinical_approval);

    // A person approves the clinical sign-off; the legal-governance sign-off is refused while
    // the seat is vacant.
    let (status, body) = fixture
        .invoke(
            "research.output_signoff",
            json!({"output_id": output_id, "role": "legal_governance"}),
        )
        .await;
    assert_eq!(status, 200, "the legal-governance sign-off opens: {body}");
    let legal_approval = output(&body)["approval_id"].clone();
    // R16-B: seat the deciding person on a position that holds the clinical sign-off authority
    // the AHTAPol profile's `publication.role_authorities` requires.
    let reviewer_id: Uuid =
        sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = 'dev:reviewer'")
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("the reviewer user");
    let seat_id: Uuid = sqlx::query_scalar(
        "INSERT INTO position (tenant_id, chain, scope_kind, title, holder_user_id, status)
         VALUES ($1, 'line', 'tenant', 'HTA analyst', $2, 'active') RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(reviewer_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seat the clinical sign-off holder");
    sqlx::query(
        "INSERT INTO position_authority
             (tenant_id, position_id, action, decision_class, allowed, updated_by)
         VALUES ($1, $2, 'research.output_signoff_clinical', 'approve', true, $3)",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(seat_id)
    .bind(fixture.seeded.user_id)
    .execute(&fixture.pg.super_pool)
    .await
    .expect("grant the clinical sign-off authority");
    let (status, body) = fixture
        .running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({"approval_id": clinical_approval, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 200,
        "a person approves the clinical sign-off: {body}"
    );
    let (status, body) = fixture
        .running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({"approval_id": legal_approval, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 409,
        "the legal-governance sign-off stays behind the vacant seat: {body}"
    );
    assert_eq!(body["type"], "position_vacant", "{body}");

    // With every role signed over the exact artifact, the publication gate opens (dual control
    // requires two decisions).
    for role in ["economic", "legal_governance"] {
        sqlx::query(
            "INSERT INTO approval (tenant_id, gate, kind, status, meta)
             VALUES ($1, 'research.output.signoff', 'signoff', 'approved',
                     jsonb_build_object('target', 'research_output/' || $2::text, 'role', $3,
                                        'artifact_hash', $4))",
        )
        .bind(fixture.seeded.tenant_id)
        .bind(output_id)
        .bind(role)
        .bind(&artifact_hash)
        .execute(&fixture.pg.super_pool)
        .await
        .expect("seed an approved sign-off");
    }
    let (status, body) = fixture
        .invoke("research.output_publish", json!({"output_id": output_id}))
        .await;
    assert_eq!(status, 200, "all sign-off roles signed: {body}");
    assert_eq!(output(&body)["status"], "pending");
    assert_eq!(output(&body)["required_decisions"], 2);
}

/// R15.4 — the legal profile's `terminology_bindings` scope the ordinary guideline registry
/// and the terminology mapping: undeclared jurisdictions/authority types and undeclared mapping
/// methods are refused; an ordinary guideline registers with `canonicity = ordinary` and reads
/// back; a profile declaring a narrower confidence range narrows the accepted range.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn legal_guideline_registry_and_mapping_vocabulary_are_profile_scoped() {
    let fixture = Fixture::new_for("legal").await;

    let (status, body) = fixture
        .invoke(
            "research.guideline_register",
            json!({
                "project_id": fixture.project_id,
                "protocol_version_id": fixture.protocol_version_id,
                "title": "Polish clinical guideline 2026",
                "issuer": "AOTMiT",
                "jurisdiction": "PL",
                "authority_type": "guideline",
                "published_year": 2026,
                "document_id": fixture.document_id
            }),
        )
        .await;
    assert_eq!(status, 201, "an ordinary guideline registers: {body}");
    let guideline_id = output(&body)["id"].clone();
    assert_eq!(output(&body)["canonicity"], "ordinary");
    assert_eq!(output(&body)["jurisdiction"], "PL");

    let (status, body) = fixture
        .invoke(
            "research.guideline_register",
            json!({
                "project_id": fixture.project_id,
                "protocol_version_id": fixture.protocol_version_id,
                "title": "Martian guideline",
                "issuer": "Martian body",
                "jurisdiction": "Mars",
                "document_id": fixture.document_id
            }),
        )
        .await;
    assert_eq!(status, 422, "an undeclared jurisdiction is refused: {body}");
    let (status, body) = fixture
        .invoke(
            "research.guideline_register",
            json!({
                "project_id": fixture.project_id,
                "protocol_version_id": fixture.protocol_version_id,
                "title": "Unanchored guideline",
                "issuer": "AOTMiT",
                "jurisdiction": "PL"
            }),
        )
        .await;
    assert_eq!(status, 422, "an unanchored guideline is refused: {body}");

    let (status, body) = fixture
        .invoke(
            "research.guideline_get",
            json!({"guideline_id": guideline_id}),
        )
        .await;
    assert_eq!(status, 200, "the guideline reads by id: {body}");
    assert_eq!(output(&body)["guideline"]["id"], guideline_id);
    let (status, body) = fixture
        .invoke(
            "research.guideline_get",
            json!({"project_id": fixture.project_id}),
        )
        .await;
    assert_eq!(status, 200, "the registry lists: {body}");
    assert_eq!(
        output(&body)["guidelines"].as_array().map(Vec::len),
        Some(1)
    );

    // The legal profile's method vocabulary scopes the mapping method.
    let mapping_input = |version: Uuid, method: &str, confidence: f64| {
        json!({
            "protocol_version_id": version,
            "statement": "The ICD-10 term maps to the SNOMED concept.",
            "assertion_basis": "expert_assertion",
            "basis_text": "expert panel",
            "from_vocabulary": "icd10",
            "from_code": "I10",
            "to_vocabulary": "snomed",
            "to_code": "38341003",
            "relation": "exact",
            "method": method,
            "confidence": confidence
        })
    };
    let (status, body) = fixture
        .invoke(
            "research.mapping_propose",
            mapping_input(fixture.protocol_version_id, "manual", 0.8),
        )
        .await;
    assert_eq!(status, 201, "a declared mapping method is accepted: {body}");
    let (status, body) = fixture
        .invoke(
            "research.mapping_propose",
            mapping_input(fixture.protocol_version_id, "telepathy", 0.8),
        )
        .await;
    assert_eq!(
        status, 422,
        "an undeclared mapping method is refused: {body}"
    );
    let (status, body) = fixture
        .invoke(
            "research.mapping_propose",
            mapping_input(fixture.protocol_version_id, "manual", 1.4),
        )
        .await;
    assert_eq!(status, 422, "a confidence above 1 is refused: {body}");

    // A profile that declares a narrower confidence range scopes that range.
    let (status, body) = fixture
        .invoke(
            "research.profile_create",
            json!({"key": "narrow-legal", "name": "Narrow legal profile"}),
        )
        .await;
    assert_eq!(status, 201, "research.profile_create: {body}");
    let profile_id = output(&body)["id"].clone();
    let (status, body) = fixture
        .invoke(
            "research.profile_version",
            json!({
                "profile_id": profile_id,
                "definition": {
                    "field": "legal",
                    "terminology_bindings": {
                        "methods": ["manual"],
                        "min_confidence": 0.4,
                        "max_confidence": 0.9,
                        "jurisdictions": ["PL"],
                        "authority_types": ["guideline"]
                    }
                }
            }),
        )
        .await;
    assert_eq!(status, 201, "research.profile_version: {body}");
    let version_id = output(&body)["id"].clone();
    let (status, body) = fixture
        .invoke(
            "research.profile_activate",
            json!({"version_id": version_id}),
        )
        .await;
    assert_eq!(status, 200, "research.profile_activate: {body}");

    // A second project and protocol version pinned to the narrow profile.
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Narrow programme') RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed programme");
    let narrow_project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'narrow-legal-project', 'Narrow legal project', $2) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(programme)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed narrow project");
    let narrow_protocol: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol (tenant_id, key, title, project_id)
         VALUES ($1, 'narrow-legal-protocol', 'Narrow legal protocol', $2) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(narrow_project)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed narrow protocol");
    let narrow_definition = json!({"question": "narrow question"});
    let narrow_version: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol_version
             (tenant_id, protocol_id, version_no, definition, content_hash, status)
         VALUES ($1, $2, 1, $3, $4, 'draft') RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(narrow_protocol)
    .bind(&narrow_definition)
    .bind(content_hash(&narrow_definition))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed narrow protocol version");
    let (status, body) = fixture
        .invoke(
            "research.profile_pin",
            json!({"project_id": narrow_project, "version_id": version_id}),
        )
        .await;
    assert_eq!(status, 200, "research.profile_pin: {body}");
    let (status, body) = fixture
        .invoke(
            "research.mapping_propose",
            mapping_input(narrow_version, "manual", 0.2),
        )
        .await;
    assert_eq!(
        status, 422,
        "a confidence below the profile's min_confidence is refused: {body}"
    );
    let (status, body) = fixture
        .invoke(
            "research.mapping_propose",
            mapping_input(narrow_version, "manual", 0.6),
        )
        .await;
    assert_eq!(
        status, 201,
        "a confidence inside the profile's range is accepted: {body}"
    );
}

/// R20.15 — extraction and appraisal proposals accept the rich `ProposalBundle`
/// (classification, calibrated confidence, alternatives, validation issues), echo it back and
/// refuse a malformed bundle before any write.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn proposals_carry_the_rich_bundle_and_refuse_a_malformed_one() {
    let fixture = Fixture::new().await;

    let (status, body) = fixture
        .invoke(
            "research.extract_propose",
            json!({
                "project_id": fixture.project_id,
                "protocol_version_id": fixture.protocol_version_id,
                "document_id": fixture.document_id,
                "schema_key": "market_evidence",
                "fields": {"claim": "demand grew 12%"},
                "classification": "primary",
                "calibrated_confidence": 0.72,
                "alternatives": [{"claim": "demand fell", "confidence": 0.1}],
                "validation_issues": ["no publication date recorded"],
            }),
        )
        .await;
    assert_eq!(status, 201, "extraction with bundle: {body}");
    let out = output(&body);
    assert_eq!(out["classification"], json!("primary"));
    assert_eq!(out["calibrated_confidence"], json!(0.72));
    assert_eq!(
        out["alternatives"].as_array().map(Vec::len),
        Some(1),
        "{body}"
    );
    assert_eq!(
        out["validation_issues"],
        json!(["no publication date recorded"])
    );

    for (field, value) in [
        ("calibrated_confidence", json!(1.5)),
        ("alternatives", json!("not-an-array")),
        ("validation_issues", json!([42])),
        ("classification", json!("  ")),
    ] {
        let mut input = json!({
            "project_id": fixture.project_id,
            "protocol_version_id": fixture.protocol_version_id,
            "document_id": fixture.document_id,
            "schema_key": "market_evidence",
            "fields": {"claim": "demand grew 12%"},
        });
        input[field] = value;
        let (status, refused) = fixture.invoke("research.extract_propose", input).await;
        assert_eq!(status, 422, "malformed {field} refused: {refused}");
    }

    let (status, body) = fixture
        .invoke(
            "research.appraise_draft",
            json!({
                "project_id": fixture.project_id,
                "protocol_version_id": fixture.protocol_version_id,
                "target_kind": "document",
                "target_id": fixture.document_id,
                "framework": "applicability",
                "judgements": {"relevance": "high", "confidence": "medium"},
                "classification": "secondary",
                "calibrated_confidence": 0.6,
                "alternatives": [{"relevance": "low"}],
                "validation_issues": [{"code": "incomplete", "detail": "one criterion missing"}],
            }),
        )
        .await;
    assert_eq!(status, 201, "appraisal with bundle: {body}");
    let out = output(&body);
    assert_eq!(out["classification"], json!("secondary"));
    assert_eq!(out["calibrated_confidence"], json!(0.6));
    assert_eq!(out["alternatives"].as_array().map(Vec::len), Some(1));
    assert_eq!(out["validation_issues"].as_array().map(Vec::len), Some(1));

    let (status, refused) = fixture
        .invoke(
            "research.appraise_draft",
            json!({
                "project_id": fixture.project_id,
                "protocol_version_id": fixture.protocol_version_id,
                "target_kind": "document",
                "target_id": fixture.document_id,
                "framework": "applicability",
                "judgements": {"relevance": "high"},
                "calibrated_confidence": -0.2,
            }),
        )
        .await;
    assert_eq!(status, 422, "negative confidence refused: {refused}");
    let _ = (&fixture.pg, &fixture.seeded);
}
