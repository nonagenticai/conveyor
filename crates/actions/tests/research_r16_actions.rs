//! R16-B (#3423) — the research capability's action and consumer wiring: profile vocabulary
//! enforcement (claim kind, interpretation state, protocol question/eligibility, mapping
//! relation/vocabulary, screening decisions, evidence languages, guideline authority type,
//! economic-model inputs, sign-off role authorities), rights enforcement (store / process /
//! display and profile defaults), capability-pack entitlement, the multi-target manifest and
//! snapshot verification, the docs-subtree repo capture and the reverse brand-fact read.

use crate::support;

use conveyor_domain::compare::content_hash;
use conveyor_store::record::record_page::sha256_hex;
use serde_json::{Value, json};
use uuid::Uuid;

const ALICE: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn finite(value: &Value, label: &str) -> f64 {
    value
        .as_f64()
        .filter(|number| number.is_finite())
        .unwrap_or_else(|| panic!("{label} must be a finite number: {value:?}"))
}

async fn call(running: &support::Running, action: &str, input: Value) -> (u16, Value) {
    running.invoke(action, ALICE, input, None, None, None).await
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
    project_id: Uuid,
    protocol_version_id: Uuid,
}

impl Fixture {
    async fn activated(consumer: &str) -> Fixture {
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
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            running,
            project_id,
            protocol_version_id,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, ALICE, input, None, None, None)
            .await
    }

    async fn invoke_as(&self, action: &str, token: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, token, input, None, None, None)
            .await
    }

    async fn seed_document(&self, title: &str, hash: &str) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO document (tenant_id, title, content_hash)
             VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(title)
        .bind(hash)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed document")
    }

    async fn seed_seat(&self, holder: Uuid, authority: Option<&str>) -> Uuid {
        seed_authority_seat(
            &self.pg,
            self.seeded.tenant_id,
            self.seeded.user_id,
            holder,
            authority,
        )
        .await
    }
}

async fn seed_authority_seat(
    pg: &support::Pg,
    tenant_id: Uuid,
    updated_by: Uuid,
    holder: Uuid,
    authority: Option<&str>,
) -> Uuid {
    let title = authority.unwrap_or("R16 seat");
    // The position unique index is NULLS NOT DISTINCT over a tenant-scoped root seat, so pick
    // an unused job key when the tenant has a job catalogue (two tenant seats must not collide).
    let job_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT j.id FROM job_catalogue j
          WHERE j.tenant_id = $1
            AND NOT EXISTS (
                SELECT 1 FROM position p
                 WHERE p.tenant_id = j.tenant_id AND p.job_id = j.id
                   AND p.chain = 'line' AND p.scope_kind = 'tenant'
                   AND p.parent_position_id IS NULL
            )
          ORDER BY j.id
          LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(&pg.super_pool)
    .await
    .expect("pick a free job for the seat");
    let seat_id: Uuid = sqlx::query_scalar(
        "INSERT INTO position (tenant_id, chain, scope_kind, job_id, title, holder_user_id, status)
         VALUES ($1, 'line', 'tenant', $2, $3, $4, 'active') RETURNING id",
    )
    .bind(tenant_id)
    .bind(job_id)
    .bind(title)
    .bind(holder)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed seat");
    if let Some(action) = authority {
        sqlx::query(
            "INSERT INTO position_authority
                 (tenant_id, position_id, action, decision_class, allowed, updated_by)
             VALUES ($1, $2, $3, 'approve', true, $4)",
        )
        .bind(tenant_id)
        .bind(seat_id)
        .bind(action)
        .bind(updated_by)
        .execute(&pg.super_pool)
        .await
        .expect("seed authority");
    }
    seat_id
}

async fn seed_project(pg: &support::Pg, tenant_id: Uuid, key: &str) -> Uuid {
    let programme: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
            .bind(tenant_id)
            .bind(format!("Programme {key}"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("seed programme");
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'R16 project', $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(key)
    .bind(programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed project")
}

async fn seed_compiled_output(fixture: &Fixture, key: &str) -> (Uuid, String) {
    let tenant = fixture.seeded.tenant_id;
    let document_id: Uuid = fixture
        .seed_document(&format!("R16 output {key}"), &"f".repeat(64))
        .await;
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

async fn seed_verified_output(fixture: &Fixture, key: &str) -> (Uuid, String, Uuid) {
    let tenant = fixture.seeded.tenant_id;
    let counts = json!({"claims": 0, "observations": 0, "analysis_runs": 0});
    let counts_hash = content_hash(&counts);
    let json_body = serde_json::to_string(&json!({
        "schema": "r16",
        "counts": counts,
        "canonical_counts_hash": counts_hash
    }))
    .expect("render the json artifact body");
    let bodies = [
        ("json", json_body.as_str()),
        ("html", "<html><body>r16</body></html>"),
        ("csv", "column,value\nr16,1\n"),
    ];
    let mut documents = serde_json::Map::new();
    let mut html_document_id = Uuid::nil();
    let mut artifact_hash = String::new();
    for (format, body) in bodies {
        let hash = sha256_hex(body.as_bytes());
        let document_id: Uuid = sqlx::query_scalar(
            "INSERT INTO document (tenant_id, title, content_hash, body)
             VALUES ($1, $2, $3, $4) RETURNING id",
        )
        .bind(tenant)
        .bind(format!("R16 {key} {format}"))
        .bind(&hash)
        .bind(body)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("seed output document");
        if format == "json" {
            artifact_hash = hash.clone();
        }
        if format == "html" {
            html_document_id = document_id;
        }
        documents.insert(
            format.to_owned(),
            json!({"document_id": document_id, "content_hash": hash}),
        );
    }
    let asset_id: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title)
         VALUES ($1, 'publication', $2, 'Verified research output') RETURNING id",
    )
    .bind(tenant)
    .bind(key)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed governed asset");
    let snapshot = json!({"schema": "conveyor.research.output_snapshot/1", "key": key});
    let snapshot_hash = content_hash(&snapshot);
    let manifest = json!({
        "schema": "conveyor.research.output_manifest/1",
        "snapshot_hash": snapshot_hash,
        "artifact_hash": artifact_hash,
        "counts": counts,
        "canonical_counts_hash": counts_hash,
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
    .bind(Value::Object(documents))
    .bind(&artifact_hash)
    .bind(&manifest)
    .bind(&manifest_hash)
    .bind(asset_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed verified output");
    (output_id, artifact_hash, html_document_id)
}

/// R16-B — AHTAPol's pinned profile scopes claim kinds, protocol question/eligibility schemas,
/// evidence languages and rights defaults, mapping vocabulary and metadata, and the economic
/// model inputs (at spec creation and at run).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ahtapol_profile_vocabularies_mapping_metadata_and_economic_inputs() {
    let fixture = Fixture::activated("ahtapol").await;
    let version = fixture.protocol_version_id;
    let protocol_id: Uuid =
        sqlx::query_scalar("SELECT protocol_id FROM research_protocol_version WHERE id = $1")
            .bind(version)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("starter protocol id");
    let document_id = fixture
        .seed_document("R16 evidence document", &"e".repeat(64))
        .await;

    // Claim kind outside the pinned profile's claim_kinds is refused; a declared kind is accepted.
    let (status, body) = fixture
        .invoke(
            "research.claim_propose",
            json!({
                "protocol_version_id": version,
                "kind": "hypothesis",
                "statement": "An undeclared claim kind.",
                "assertion_basis": "expert_assertion",
                "basis_text": "expert"
            }),
        )
        .await;
    assert_eq!(status, 422, "undeclared claim kind refused: {body}");
    assert_eq!(body["errors"][0]["code"], json!("invalid_value"), "{body}");
    let (status, body) = fixture
        .invoke(
            "research.claim_propose",
            json!({
                "protocol_version_id": version,
                "kind": "finding",
                "statement": "A declared finding.",
                "assertion_basis": "expert_assertion",
                "basis_text": "expert"
            }),
        )
        .await;
    assert_eq!(status, 201, "declared claim kind accepted: {body}");

    // Protocol question and eligibility are held to the pinned profile's schemas.
    let (status, body) = fixture
        .invoke(
            "research.protocol_version",
            json!({
                "protocol_id": protocol_id,
                "definition": {"question": {"population": "adults"}}
            }),
        )
        .await;
    assert_eq!(
        status, 422,
        "missing required question fields refused: {body}"
    );
    let (status, body) = fixture
        .invoke(
            "research.protocol_version",
            json!({
                "protocol_id": protocol_id,
                "definition": {
                    "question": {
                        "population": "adults",
                        "intervention": "drug X",
                        "comparator": "standard care",
                        "outcomes": ["qaly"],
                        "timing": "12 months",
                        "setting": "outpatient",
                        "study_design": ["rct"]
                    },
                    "eligibility": {"include": "not-an-array", "exclude": []}
                }
            }),
        )
        .await;
    assert_eq!(status, 422, "mistyped eligibility refused: {body}");
    let (status, body) = fixture
        .invoke(
            "research.protocol_version",
            json!({
                "protocol_id": protocol_id,
                "definition": {
                    "question": {
                        "population": "adults",
                        "intervention": "drug X",
                        "comparator": "standard care",
                        "outcomes": ["qaly", "cost"],
                        "timing": "12 months",
                        "setting": "outpatient",
                        "study_design": ["rct"]
                    },
                    "eligibility": {"include": ["adults"], "exclude": ["children"]}
                }
            }),
        )
        .await;
    assert_eq!(
        status, 201,
        "a conforming protocol version is accepted: {body}"
    );

    // Evidence language is validated against the pinned profile and rights defaults merge under
    // the caller's explicit keys.
    let (status, body) = fixture
        .invoke(
            "research.evidence_capture",
            json!({
                "document_id": document_id,
                "protocol_version_id": version,
                "locator": "p. 1",
                "language": "xx"
            }),
        )
        .await;
    assert_eq!(status, 422, "language outside the profile refused: {body}");
    let (status, body) = fixture
        .invoke(
            "research.evidence_capture",
            json!({
                "document_id": document_id,
                "protocol_version_id": version,
                "locator": "p. 2",
                "language": "PL",
                "rights": {"export": true}
            }),
        )
        .await;
    assert_eq!(status, 201, "evidence with a profile language: {body}");
    let evidence = output(&body);
    assert_eq!(evidence["meta"]["language"], json!("pl"), "{evidence}");
    assert_eq!(evidence["rights"]["default_display"], json!("restricted"));
    assert_eq!(evidence["rights"]["store"], json!(true));
    assert_eq!(evidence["rights"]["process"], json!(true));
    assert_eq!(evidence["rights"]["redistribute"], json!(false));
    assert_eq!(
        evidence["rights"]["export"],
        json!(true),
        "the caller's explicit key wins over the profile default: {evidence}"
    );

    // Mapping vocabulary and metadata: undeclared vocabulary refused, declared accepted with
    // effective interval / licence / display class; inverted interval and bad class refused.
    let mapping_input = |from_vocabulary: &str,
                         relation: &str,
                         effective_from: Option<&str>,
                         effective_to: Option<&str>,
                         display_class: Option<&str>| {
        let mut input = json!({
            "protocol_version_id": version,
            "statement": "ICD-10 I10 maps to SNOMED 38341003.",
            "assertion_basis": "expert_assertion",
            "basis_text": "expert panel",
            "from_vocabulary": from_vocabulary,
            "from_code": "I10",
            "to_vocabulary": "snomed",
            "to_code": "38341003",
            "relation": relation,
            "method": "manual",
            "confidence": 0.9
        });
        if let Some(from) = effective_from {
            input["effective_from"] = json!(from);
        }
        if let Some(to) = effective_to {
            input["effective_to"] = json!(to);
        }
        if let Some(class) = display_class {
            input["display_class"] = json!(class);
        }
        input
    };
    let (status, body) = fixture
        .invoke(
            "research.mapping_propose",
            mapping_input("loinc", "exact", None, None, None),
        )
        .await;
    assert_eq!(status, 422, "undeclared mapping vocabulary refused: {body}");
    let (status, body) = fixture
        .invoke(
            "research.mapping_propose",
            json!({
                "protocol_version_id": version,
                "statement": "ICD-10 I10 maps to SNOMED 38341003.",
                "assertion_basis": "expert_assertion",
                "basis_text": "expert panel",
                "from_vocabulary": "icd10",
                "from_code": "I10",
                "from_label": "Essential hypertension",
                "to_vocabulary": "snomed",
                "to_code": "38341003",
                "to_label": "Hypertension",
                "relation": "exact",
                "method": "manual",
                "confidence": 0.9,
                "effective_from": "2026-01-01T00:00:00Z",
                "effective_to": "2026-12-31T00:00:00Z",
                "licence_class": "CC-BY-4.0",
                "display_class": "internal"
            }),
        )
        .await;
    assert_eq!(status, 201, "declared mapping vocabulary accepted: {body}");
    let mapping = &output(&body)["mapping"];
    assert!(mapping["effective_from"].is_string(), "{mapping}");
    assert!(mapping["effective_to"].is_string(), "{mapping}");
    assert_eq!(mapping["licence_class"], json!("CC-BY-4.0"));
    assert_eq!(mapping["display_class"], json!("internal"));
    let mapping_id = mapping["id"].as_str().expect("mapping id").to_owned();
    let (status, got) = fixture
        .invoke("research.mapping_get", json!({"mapping_id": mapping_id}))
        .await;
    assert_eq!(status, 200, "mapping_get: {got}");
    assert_eq!(output(&got)["licence_class"], json!("CC-BY-4.0"));
    assert_eq!(output(&got)["display_class"], json!("internal"));
    let (status, body) = fixture
        .invoke(
            "research.mapping_propose",
            mapping_input(
                "icd10",
                "exact",
                Some("2027-01-01T00:00:00Z"),
                Some("2026-01-01T00:00:00Z"),
                None,
            ),
        )
        .await;
    assert_eq!(status, 422, "inverted effective interval refused: {body}");
    let (status, body) = fixture
        .invoke(
            "research.mapping_propose",
            mapping_input("icd10", "exact", None, None, Some("secret")),
        )
        .await;
    assert_eq!(status, 422, "unknown display class refused: {body}");
    let (status, body) = fixture
        .invoke(
            "research.mapping_propose",
            mapping_input("icd10", "exact", Some("not-a-timestamp"), None, None),
        )
        .await;
    assert_eq!(status, 422, "malformed effective_from refused: {body}");

    // Economic-model inputs are required for economic methods on the pinned AHTAPol profile.
    let (status, body) = fixture
        .invoke(
            "research.analysis_spec",
            json!({
                "project_id": fixture.project_id,
                "method": "cost_effectiveness",
                "parameters": {
                    "comparator": {"cost": 1000.0, "effect": 1.0},
                    "intervention": {"cost": 5000.0, "effect": 1.5},
                    "willingness_to_pay": 30000.0
                },
                "inputs": [{"kind": "document", "id": document_id}]
            }),
        )
        .await;
    assert_eq!(status, 422, "missing economic-model inputs refused: {body}");
    let economic_parameters = json!({
        "comparator": {"cost": 1000.0, "effect": 1.0},
        "intervention": {"cost": 5000.0, "effect": 1.5},
        "willingness_to_pay": 30000.0,
        "perspective": "healthcare_payer",
        "time_horizon": "lifetime",
        "discount_rate": 0.035,
        "cycle_length": 1.0
    });
    let (status, body) = fixture
        .invoke(
            "research.analysis_spec",
            json!({
                "project_id": fixture.project_id,
                "method": "cost_effectiveness",
                "parameters": economic_parameters,
                "inputs": [{"kind": "document", "id": document_id}]
            }),
        )
        .await;
    assert_eq!(status, 200, "economic inputs present: {body}");
    let spec_id = output(&body)["spec_id"].clone();
    let (status, body) = fixture
        .invoke("research.analysis_run", json!({"spec_id": spec_id}))
        .await;
    assert_eq!(status, 200, "the economic run executes: {body}");

    // A raw spec missing the economic inputs is also refused at run time.
    let raw_spec: Uuid = sqlx::query_scalar(
        "INSERT INTO research_analysis_spec
             (tenant_id, project_id, method, estimand, parameters, inputs, tolerance,
              canonical_hash)
         VALUES ($1, $2, 'cost_effectiveness', '', $3, $4, $5, $6) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(fixture.project_id)
    .bind(json!({
        "comparator": {"cost": 1000.0, "effect": 1.0},
        "intervention": {"cost": 5000.0, "effect": 1.5},
        "willingness_to_pay": 30000.0
    }))
    .bind(json!([{"kind": "document", "id": document_id}]))
    .bind(json!({"relative": 1e-9, "absolute": 1e-12}))
    .bind("b".repeat(64))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed a spec missing economic inputs");
    let (status, body) = fixture
        .invoke("research.analysis_run", json!({"spec_id": raw_spec}))
        .await;
    assert_eq!(
        status, 422,
        "analysis_run re-checks the economic-model inputs: {body}"
    );
}

/// R16-B — the seeded deterministic `probabilistic_analysis` engine: per-parameter summaries,
/// expected/incremental outcomes with the 90% CI, identical result and manifest hashes on a
/// re-run with the same seed, and a different result for a different seed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn probabilistic_analysis_is_deterministic_and_finite() {
    let fixture = Fixture::activated("ahtapol").await;
    let document_id = fixture
        .seed_document("R16 PSA input", &"a".repeat(64))
        .await;
    let parameters = json!({
        "seed": 20261223_i64,
        "n_samples": 500,
        "confidence_level": 0.9,
        "perspective": "healthcare_payer",
        "time_horizon": "lifetime",
        "discount_rate": 0.035,
        "cycle_length": 1.0,
        "distributions": {
            "cost": {"dist": "gamma", "mean": 1000.0, "sd": 150.0},
            "effect": {"dist": "beta", "mean": 0.7, "sd": 0.1},
            "utility": {"dist": "triangular", "mean": 0.8, "sd": 0.05},
            "comparator_cost": {"dist": "normal", "mean": 800.0, "sd": 100.0},
            "comparator_effect": {"dist": "uniform", "mean": 0.5, "sd": 0.05}
        },
        "outcome": {"cost": "cost", "effect": "effect"},
        "comparator": {"cost": "comparator_cost", "effect": "comparator_effect"}
    });
    let (status, body) = fixture
        .invoke(
            "research.analysis_spec",
            json!({
                "project_id": fixture.project_id,
                "method": "probabilistic_analysis",
                "parameters": parameters.clone(),
                "inputs": [{"kind": "document", "id": document_id}]
            }),
        )
        .await;
    assert_eq!(status, 200, "PSA spec: {body}");
    let spec_id = output(&body)["spec_id"].clone();
    let (status, body) = fixture
        .invoke("research.analysis_run", json!({"spec_id": spec_id.clone()}))
        .await;
    assert_eq!(status, 200, "first PSA run: {body}");
    let first = output(&body).clone();
    assert_eq!(first["executor_kind"], json!("in_process"));
    assert_eq!(first["seed"], json!(20261223_i64));
    let (status, body) = fixture
        .invoke("research.analysis_run", json!({"spec_id": spec_id.clone()}))
        .await;
    assert_eq!(status, 200, "second PSA run: {body}");
    let second = output(&body).clone();
    assert_eq!(first["result_hash"], second["result_hash"]);
    assert_eq!(first["manifest_hash"], second["manifest_hash"]);

    let result_id = first["result_document_id"]
        .as_str()
        .expect("result document id")
        .to_owned();
    let body_text: String = sqlx::query_scalar("SELECT body FROM document WHERE id = $1")
        .bind(Uuid::parse_str(&result_id).expect("uuid"))
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("result document body");
    let result: Value = serde_json::from_str(&body_text).expect("result json");
    assert_eq!(result["method"], json!("probabilistic_analysis"));
    assert_eq!(result["n_samples"], json!(500));
    assert!((finite(&result["confidence_level"], "confidence_level") - 0.9).abs() < 1e-9);
    for name in [
        "cost",
        "effect",
        "utility",
        "comparator_cost",
        "comparator_effect",
    ] {
        let stats = &result["distributions"][name];
        let mean = finite(&stats["mean"], "distribution mean");
        let p05 = finite(&stats["p05"], "distribution p05");
        let p50 = finite(&stats["p50"], "distribution p50");
        let p95 = finite(&stats["p95"], "distribution p95");
        assert!(
            p05 <= p50 && p50 <= p95,
            "{name}: quantiles ordered {stats}"
        );
        assert!(mean.is_finite(), "{name}: mean finite");
    }
    let cost_mean = finite(&result["outcomes"]["cost"]["mean"], "cost mean");
    let effect_mean = finite(&result["outcomes"]["effect"]["mean"], "effect mean");
    assert!(
        (800.0..1200.0).contains(&cost_mean),
        "cost mean: {cost_mean}"
    );
    assert!(
        (0.5..0.9).contains(&effect_mean),
        "effect mean: {effect_mean}"
    );
    assert_eq!(finite(&result["expected_cost"], "expected_cost"), cost_mean);
    assert_eq!(
        finite(&result["expected_effect"], "expected_effect"),
        effect_mean
    );
    for name in ["cost", "effect"] {
        let stats = &result["outcomes"][name];
        let mean = finite(&stats["mean"], "outcome mean");
        let lower = finite(&stats["ci_lower"], "ci_lower");
        let upper = finite(&stats["ci_upper"], "ci_upper");
        assert!(
            lower <= mean && mean <= upper,
            "{name}: CI brackets mean {stats}"
        );
    }
    assert!(
        result["incremental"]["cost"]["mean"].is_number(),
        "incremental result carries a cost mean: {result}"
    );
    let incremental_cost = finite(&result["incremental_cost"], "incremental_cost");
    let incremental_effect = finite(&result["incremental_effect"], "incremental_effect");
    assert!(
        (100.0..300.0).contains(&incremental_cost),
        "incremental cost: {incremental_cost}"
    );
    assert!(
        (0.1..0.3).contains(&incremental_effect),
        "incremental effect: {incremental_effect}"
    );
    let _ = finite(&result["icer"], "icer");

    // A different seed changes the draw (different result hash).
    let mut other_parameters = parameters.clone();
    other_parameters["seed"] = json!(20261224_i64);
    let (status, body) = fixture
        .invoke(
            "research.analysis_spec",
            json!({
                "project_id": fixture.project_id,
                "method": "probabilistic_analysis",
                "parameters": other_parameters,
                "inputs": [{"kind": "document", "id": document_id}]
            }),
        )
        .await;
    assert_eq!(status, 200, "other-seed spec: {body}");
    let other_spec = output(&body)["spec_id"].clone();
    let (status, body) = fixture
        .invoke("research.analysis_run", json!({"spec_id": other_spec}))
        .await;
    assert_eq!(status, 200, "other-seed run: {body}");
    assert_ne!(first["result_hash"], output(&body)["result_hash"]);

    // An unknown distribution family is refused at run with a typed 422.
    let (status, body) = fixture
        .invoke(
            "research.analysis_spec",
            json!({
                "project_id": fixture.project_id,
                "method": "probabilistic_analysis",
                "parameters": {
                    "seed": 1,
                    "perspective": "payer",
                    "time_horizon": "lifetime",
                    "discount_rate": 0.035,
                    "cycle_length": 1.0,
                    "distributions": {"x": {"dist": "cauchy", "mean": 1.0, "sd": 1.0}},
                    "outcome": "x"
                },
                "inputs": [{"kind": "document", "id": document_id}]
            }),
        )
        .await;
    assert_eq!(status, 200, "bad-distribution spec: {body}");
    let bad_spec = output(&body)["spec_id"].clone();
    let (status, body) = fixture
        .invoke("research.analysis_run", json!({"spec_id": bad_spec}))
        .await;
    assert_eq!(status, 422, "unknown distribution refused: {body}");
}

/// R16-B — a custom pinned profile scopes claim kinds/interpretation states, mapping relation
/// and vocabulary, screening decisions, and the capability-pack entitlement (no packs installed
/// keeps the profile methods gate; once a pack is installed the providing pack must be enabled
/// and installed).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn custom_profile_scopes_claim_mapping_screening_and_packs() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (status, body) = call(
        &running,
        "research.profile_create",
        json!({"key": "r16-custom", "name": "R16 custom profile"}),
    )
    .await;
    assert_eq!(status, 201, "profile_create: {body}");
    let profile_id = output(&body)["id"].as_str().expect("profile id").to_owned();
    let (status, body) = call(
        &running,
        "research.profile_version",
        json!({
            "profile_id": profile_id,
            "definition": {
                "field": "custom",
                "claim_kinds": ["finding", "interpretation", "mapping"],
                "interpretation_states": ["machine_proposed"],
                "question": {"ask": {"type": "string", "required": true}},
                "eligibility": {
                    "include": {"type": "array", "required": true},
                    "exclude": {"type": "array", "required": true}
                },
                "screening": {"decisions": ["include", "exclude"]},
                "terminology_bindings": {
                    "relations": ["exact"],
                    "vocabularies": ["snomed"]
                },
                "enabled_packs": ["evidence-synthesis"],
                "enabled_methods": ["meta_analysis"]
            }
        }),
    )
    .await;
    assert_eq!(status, 201, "profile_version: {body}");
    let version_id = output(&body)["id"].as_str().expect("version id").to_owned();
    let (status, body) = call(
        &running,
        "research.profile_activate",
        json!({"version_id": version_id}),
    )
    .await;
    assert_eq!(status, 200, "profile_activate: {body}");
    let project_id = seed_project(&pg, seeded.tenant_id, "r16-custom-project").await;
    let (status, body) = call(
        &running,
        "research.profile_pin",
        json!({"project_id": project_id, "version_id": version_id}),
    )
    .await;
    assert_eq!(status, 200, "profile_pin: {body}");
    let protocol_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol (tenant_id, key, title, project_id)
         VALUES ($1, 'r16-custom-protocol', 'R16 custom protocol', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed protocol");

    // Protocol question schema.
    let (status, body) = call(
        &running,
        "research.protocol_version",
        json!({
            "protocol_id": protocol_id,
            "definition": {"question": {"unexpected": "value"}}
        }),
    )
    .await;
    assert_eq!(
        status, 422,
        "question outside the profile schema refused: {body}"
    );
    let (status, body) = call(
        &running,
        "research.protocol_version",
        json!({
            "protocol_id": protocol_id,
            "definition": {
                "question": {"ask": "which terms align"},
                "eligibility": {"include": [], "exclude": []}
            }
        }),
    )
    .await;
    assert_eq!(status, 201, "conforming protocol version: {body}");
    let protocol_version_id = output(&body)["id"]
        .as_str()
        .expect("protocol version id")
        .to_owned();
    let protocol_version: Uuid = Uuid::parse_str(&protocol_version_id).expect("uuid");

    // Claim kind and interpretation state.
    let (status, body) = call(
        &running,
        "research.claim_propose",
        json!({
            "protocol_version_id": protocol_version,
            "kind": "recommendation",
            "statement": "Not a declared claim kind."
        }),
    )
    .await;
    assert_eq!(status, 422, "undeclared claim kind refused: {body}");
    let (status, body) = call(
        &running,
        "research.claim_propose",
        json!({
            "protocol_version_id": protocol_version,
            "kind": "interpretation",
            "statement": "An interpretation above the profile vocabulary.",
            "assertion_basis": "expert_assertion",
            "basis_text": "expert",
            "interpretation_state": "non_authoritative_summary"
        }),
    )
    .await;
    assert_eq!(
        status, 422,
        "undeclared interpretation state refused: {body}"
    );
    let (status, body) = call(
        &running,
        "research.claim_propose",
        json!({
            "protocol_version_id": protocol_version,
            "kind": "interpretation",
            "statement": "A machine-proposed interpretation.",
            "assertion_basis": "expert_assertion",
            "basis_text": "expert",
            "interpretation_state": "machine_proposed"
        }),
    )
    .await;
    assert_eq!(
        status, 201,
        "declared interpretation state accepted: {body}"
    );

    // Mapping relation and vocabulary scope.
    let (status, body) = call(
        &running,
        "research.mapping_propose",
        json!({
            "protocol_version_id": protocol_version,
            "statement": "A broader mapping.",
            "assertion_basis": "expert_assertion",
            "basis_text": "expert",
            "from_vocabulary": "snomed",
            "from_code": "A",
            "to_vocabulary": "snomed",
            "to_code": "B",
            "relation": "broader",
            "method": "manual",
            "confidence": 0.8
        }),
    )
    .await;
    assert_eq!(status, 422, "undeclared mapping relation refused: {body}");
    let (status, body) = call(
        &running,
        "research.mapping_propose",
        json!({
            "protocol_version_id": protocol_version,
            "statement": "An undeclared vocabulary.",
            "assertion_basis": "expert_assertion",
            "basis_text": "expert",
            "from_vocabulary": "icd10",
            "from_code": "A",
            "to_vocabulary": "snomed",
            "to_code": "B",
            "relation": "exact",
            "method": "manual",
            "confidence": 0.8
        }),
    )
    .await;
    assert_eq!(status, 422, "undeclared mapping vocabulary refused: {body}");
    let (status, body) = call(
        &running,
        "research.mapping_propose",
        json!({
            "protocol_version_id": protocol_version,
            "statement": "An exact mapping.",
            "assertion_basis": "expert_assertion",
            "basis_text": "expert",
            "from_vocabulary": "snomed",
            "from_code": "A",
            "to_vocabulary": "snomed",
            "to_code": "B",
            "relation": "exact",
            "method": "manual",
            "confidence": 0.8
        }),
    )
    .await;
    assert_eq!(status, 201, "declared mapping scope accepted: {body}");

    // Screening decision vocabulary.
    let source_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_source (tenant_id, kind, title, content_hash)
         VALUES ($1, 'report', 'R16 source', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind("c".repeat(64))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed source");
    let seat_id =
        seed_authority_seat(&pg, seeded.tenant_id, seeded.user_id, seeded.user_id, None).await;
    let assignment_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_screening_assignment
             (tenant_id, protocol_version_id, source_id, stage, round_number,
              reviewer_position_id)
         VALUES ($1, $2, $3, 'title_abstract', 1, $4) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(protocol_version)
    .bind(source_id)
    .bind(seat_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed assignment");
    let (status, body) = call(
        &running,
        "research.screen_decide",
        json!({"assignment_id": assignment_id, "decision": "maybe"}),
    )
    .await;
    assert_eq!(status, 422, "undeclared screening decision refused: {body}");

    // Pack entitlement: with no installed packs the method runs on enabled_methods alone; after
    // any pack is installed, the providing pack must be enabled and installed.
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash)
         VALUES ($1, 'R16 pack input', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind("d".repeat(64))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed document");
    let spec_input = json!({
        "project_id": project_id,
        "method": "meta_analysis",
        "parameters": {
            "studies": [
                {"effect_size": 0.2, "standard_error": 0.1, "sample_size": 100},
                {"effect_size": 0.3, "standard_error": 0.1, "sample_size": 100}
            ]
        },
        "inputs": [{"kind": "document", "id": document_id}]
    });
    let (status, body) = call(&running, "research.analysis_spec", spec_input.clone()).await;
    assert_eq!(
        status, 200,
        "no installed pack keeps the enabled_methods gate: {body}"
    );
    let (status, body) = call(
        &running,
        "research.pack_install",
        json!({"key": "appraisal"}),
    )
    .await;
    assert_eq!(status, 200, "install appraisal: {body}");
    let (status, body) = call(&running, "research.analysis_spec", spec_input.clone()).await;
    assert_eq!(
        status, 403,
        "the providing pack evidence-synthesis is not installed: {body}"
    );
    assert_eq!(body["type"], json!("pack_not_installed"), "{body}");
    assert!(body.to_string().contains("evidence-synthesis"), "{body}");
    let (status, body) = call(
        &running,
        "research.pack_install",
        json!({"key": "evidence-synthesis"}),
    )
    .await;
    assert_eq!(status, 200, "install evidence-synthesis: {body}");
    let (status, body) = call(&running, "research.analysis_spec", spec_input).await;
    assert_eq!(
        status, 200,
        "the enabled, installed pack admits the method: {body}"
    );
}

/// R16-B — the business profile enables particular packs: a method whose pack the profile does
/// not enable is refused, while an enabled and installed pack's method succeeds.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn business_profile_refuses_a_pack_it_does_not_enable() {
    let fixture = Fixture::activated("business").await;
    let document_id = fixture
        .seed_document("R16 business input", &"9".repeat(64))
        .await;
    let (status, body) = fixture
        .invoke(
            "research.analysis_spec",
            json!({
                "project_id": fixture.project_id,
                "method": "meta_analysis",
                "parameters": {
                    "studies": [
                        {"effect_size": 0.2, "standard_error": 0.1, "sample_size": 100},
                        {"effect_size": 0.3, "standard_error": 0.1, "sample_size": 100}
                    ]
                },
                "inputs": [{"kind": "document", "id": document_id}]
            }),
        )
        .await;
    assert_eq!(
        status, 422,
        "the business profile does not enable meta_analysis (R17-A dropped it from enabled_methods; \
         only evidence-synthesis provides it and business does not enable that pack): {body}"
    );
    assert_eq!(body["errors"][0]["code"], json!("invalid_value"), "{body}");
    assert!(body.to_string().contains("meta_analysis"), "{body}");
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
                "inputs": [{"kind": "document", "id": document_id}]
            }),
        )
        .await;
    assert_eq!(
        status, 200,
        "market-research is enabled and installed for experiment: {body}"
    );
}

/// R16-B — rights enforcement: store refusal on a source and on evidence, analysis-input
/// process refusal, display-denied rows refused on the list and trace reads, and the closed
/// source-kind union.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rights_refuse_store_process_and_display_on_reads() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let project_id = seed_project(&pg, seeded.tenant_id, "r16-rights-project").await;

    // Source store denial and the widened source-kind vocabulary.
    let (status, body) = call(
        &running,
        "research.source_register",
        json!({"kind": "report", "title": "Denied source", "rights": {"store": false}}),
    )
    .await;
    assert_eq!(status, 409, "store:false source refused: {body}");
    assert_eq!(body["type"], json!("rights_denied"), "{body}");
    let (status, body) = call(
        &running,
        "research.source_register",
        json!({
            "kind": "market_report",
            "title": "A business source",
            "rights": {"store": true, "process": true, "display": true}
        }),
    )
    .await;
    assert_eq!(status, 201, "a widened source kind is accepted: {body}");
    let (status, body) = call(
        &running,
        "research.source_register",
        json!({"kind": "blog_post", "title": "An unknown kind"}),
    )
    .await;
    assert_eq!(status, 422, "an unknown source kind is refused: {body}");

    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash)
         VALUES ($1, 'R16 rights document', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind("8".repeat(64))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed document");
    let (status, body) = call(
        &running,
        "research.evidence_capture",
        json!({
            "document_id": document_id,
            "locator": "p. 1",
            "rights": {"store": false}
        }),
    )
    .await;
    assert_eq!(status, 409, "store:false evidence refused: {body}");
    assert_eq!(body["type"], json!("rights_denied"), "{body}");

    // A linked source whose snapshot denies store refuses the evidence capture.
    let denied_source: Uuid = sqlx::query_scalar(
        "INSERT INTO research_source (tenant_id, kind, title, content_hash, rights)
         VALUES ($1, 'report', 'Store-denied source', $2, '{\"store\":false,\"process\":true}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind("7".repeat(64))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed denied source");
    let (status, body) = call(
        &running,
        "research.evidence_capture",
        json!({
            "research_source_id": denied_source,
            "locator": "p. 1"
        }),
    )
    .await;
    assert_eq!(status, 409, "linked source denying store refused: {body}");

    // A source whose snapshot denies processing allows storage but refuses analysis inputs.
    let process_denied_source: Uuid = sqlx::query_scalar(
        "INSERT INTO research_source (tenant_id, kind, title, content_hash, rights)
         VALUES ($1, 'report', 'Process-denied source', $2,
                 '{\"store\":true,\"process\":false,\"display\":true}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind("6".repeat(64))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed process-denied source");
    let (status, body) = call(
        &running,
        "research.evidence_capture",
        json!({
            "research_source_id": process_denied_source,
            "locator": "p. 1"
        }),
    )
    .await;
    assert_eq!(status, 201, "process-denied source still stores: {body}");
    let process_denied_evidence = output(&body)["id"]
        .as_str()
        .expect("evidence id")
        .to_owned();
    let (status, body) = call(
        &running,
        "research.analysis_spec",
        json!({
            "project_id": project_id,
            "method": "meta_analysis",
            "parameters": {"studies": []},
            "inputs": [{"kind": "research_evidence", "id": process_denied_evidence}]
        }),
    )
    .await;
    assert_eq!(
        status, 409,
        "process:false evidence refused as input: {body}"
    );
    assert_eq!(body["type"], json!("rights_denied"), "{body}");
    assert!(
        body.to_string().contains(&process_denied_evidence),
        "{body}"
    );

    // analysis_run re-checks the spec's evidence inputs.
    let raw_spec: Uuid = sqlx::query_scalar(
        "INSERT INTO research_analysis_spec
             (tenant_id, project_id, method, estimand, parameters, inputs, tolerance,
              canonical_hash)
         VALUES ($1, $2, 'meta_analysis', '', $3, $4, $5, $6) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(json!({"studies": []}))
    .bind(json!([{
        "kind": "research_evidence",
        "id": process_denied_evidence
    }]))
    .bind(json!({"relative": 1e-9, "absolute": 1e-12}))
    .bind("5".repeat(64))
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed analysis spec");
    let (status, body) = call(
        &running,
        "research.analysis_run",
        json!({"spec_id": raw_spec}),
    )
    .await;
    assert_eq!(
        status, 409,
        "analysis_run refuses process:false input: {body}"
    );
    assert_eq!(body["type"], json!("rights_denied"), "{body}");

    // A display-denied evidence row does not leak through evidence_list or claim_trace.
    let (status, body) = call(
        &running,
        "research.evidence_capture",
        json!({
            "document_id": document_id,
            "locator": "p. 9",
            "rights": {"store": true, "process": true, "display": false}
        }),
    )
    .await;
    assert_eq!(status, 201, "display-denied evidence captures: {body}");
    let display_denied_evidence = output(&body)["id"]
        .as_str()
        .expect("evidence id")
        .to_owned();
    let (status, body) = call(&running, "research.evidence_list", json!({})).await;
    assert_eq!(status, 409, "display-denied evidence is not listed: {body}");
    assert_eq!(body["type"], json!("rights_denied"), "{body}");
    assert!(
        body.to_string().contains(&display_denied_evidence),
        "{body}"
    );
    let (status, body) = call(
        &running,
        "research.claim_propose",
        json!({
            "kind": "finding",
            "statement": "A traced finding.",
            "assertion_basis": "expert_assertion",
            "basis_text": "expert"
        }),
    )
    .await;
    assert_eq!(status, 201, "claim_propose: {body}");
    let claim_id = output(&body)["id"].as_str().expect("claim id").to_owned();
    let (status, body) = call(
        &running,
        "research.claim_link_evidence",
        json!({
            "claim_id": claim_id,
            "evidence_id": display_denied_evidence,
            "relation": "supports"
        }),
    )
    .await;
    assert_eq!(status, 201, "claim_link_evidence: {body}");
    let (status, body) = call(
        &running,
        "research.claim_trace",
        json!({"claim_id": claim_id}),
    )
    .await;
    assert_eq!(status, 409, "display-denied evidence is not traced: {body}");
    assert_eq!(body["type"], json!("rights_denied"), "{body}");
    assert!(
        body.to_string().contains(&display_denied_evidence),
        "{body}"
    );
}

/// R16-B — `research.guideline_register` requires `authority_type` when the pinned legal profile
/// declares `terminology_bindings.authority_types`, and validates it against the vocabulary.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn guideline_register_requires_authority_type_when_profile_declares_it() {
    let fixture = Fixture::activated("legal").await;
    let document_id = fixture
        .seed_document("R16 guideline document", &"4".repeat(64))
        .await;
    let base = json!({
        "project_id": fixture.project_id,
        "protocol_version_id": fixture.protocol_version_id,
        "title": "Polish clinical guideline 2026",
        "issuer": "AOTMiT",
        "jurisdiction": "PL",
        "document_id": document_id
    });
    let (status, body) = fixture
        .invoke("research.guideline_register", base.clone())
        .await;
    assert_eq!(status, 422, "missing authority_type refused: {body}");
    assert!(body.to_string().contains("authority_type"), "{body}");
    let mut bogus = base.clone();
    bogus["authority_type"] = json!("blog");
    let (status, body) = fixture.invoke("research.guideline_register", bogus).await;
    assert_eq!(status, 422, "undeclared authority_type refused: {body}");
    let mut valid = base;
    valid["authority_type"] = json!("guideline");
    let (status, body) = fixture.invoke("research.guideline_register", valid).await;
    assert_eq!(status, 201, "declared authority_type accepted: {body}");
    assert_eq!(output(&body)["canonicity"], json!("ordinary"));
}

/// R16-B — `research.screen_decide` accepts `uncertain` on the AHTAPol profile and the flow
/// counts it as unsettled (never included or excluded).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn screening_uncertain_is_accepted_and_counts_as_unsettled() {
    let fixture = Fixture::activated("ahtapol").await;
    let definition = json!({
        "screening": {"decisions": ["include", "exclude", "maybe", "uncertain"]},
        "question": "Does the intervention help?"
    });
    let protocol_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol (tenant_id, key, title, project_id)
         VALUES ($1, 'r16-locked-protocol', 'R16 locked protocol', $2) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(fixture.project_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed locked protocol");
    let lock_approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, 'research.protocol.lock', 'gate', 'approved') RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed lock approval");
    let locked_version: Uuid = sqlx::query_scalar(
        "INSERT INTO research_protocol_version
             (tenant_id, protocol_id, version_no, definition, content_hash, status,
              locked_by, locked_at, approval_id)
         VALUES ($1, $2, 1, $3, $4, 'locked', $5, now(), $6) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(protocol_id)
    .bind(&definition)
    .bind(content_hash(&definition))
    .bind(fixture.seeded.user_id)
    .bind(lock_approval)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed locked protocol version");
    let source_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_source (tenant_id, kind, title, content_hash)
         VALUES ($1, 'clinical_trial', 'R16 trial', $2) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind("3".repeat(64))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed trial source");
    let seat_id = fixture.seed_seat(fixture.seeded.user_id, None).await;
    let assignment_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_screening_assignment
             (tenant_id, protocol_version_id, source_id, stage, round_number,
              reviewer_position_id)
         VALUES ($1, $2, $3, 'title_abstract', 1, $4) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(locked_version)
    .bind(source_id)
    .bind(seat_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed screening assignment");
    let (status, body) = fixture
        .invoke(
            "research.screen_decide",
            json!({"assignment_id": assignment_id, "decision": "uncertain"}),
        )
        .await;
    assert_eq!(status, 200, "an uncertain decision is accepted: {body}");
    assert_eq!(output(&body)["decision"], json!("uncertain"));
    let (status, body) = fixture
        .invoke(
            "research.flow",
            json!({"protocol_version_id": locked_version}),
        )
        .await;
    assert_eq!(status, 200, "research.flow: {body}");
    let counts = &output(&body)["counts"];
    assert_eq!(counts["records_included_title_abstract"], json!(0));
    assert_eq!(counts["records_excluded_title_abstract"], json!(0));
    assert_eq!(counts["records_unsettled_title_abstract"], json!(1));
    assert_eq!(counts["unsettled"], json!(1));
    assert_eq!(counts["included"], json!(0));
}

/// R16-B — `research.output_signoff` decisions enforce the pinned profile's
/// `publication.role_authorities`: clinical and economic holders may decide their role, another
/// seat is refused, and the vacant legal-governance seat refuses with `position_vacant`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn signoff_role_authorities_are_enforced_on_decide() {
    let fixture = Fixture::activated("ahtapol").await;
    let (output_id, _artifact_hash) = seed_compiled_output(&fixture, "r16-signoff").await;
    let reviewer_id: Uuid =
        sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = 'dev:reviewer'")
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("reviewer user");
    let reviewer_two_id: Uuid =
        sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = 'dev:reviewer2'")
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("second reviewer user");

    // Clinical sign-off: refused for a decider without the clinical authority; allowed once a
    // clinical holder is seated.
    let (status, body) = fixture
        .invoke(
            "research.output_signoff",
            json!({"output_id": output_id, "role": "clinical"}),
        )
        .await;
    assert_eq!(status, 200, "clinical sign-off opens: {body}");
    let clinical_approval = output(&body)["approval_id"].clone();
    let (status, body) = fixture
        .invoke_as(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": clinical_approval, "decision": "approve"}),
        )
        .await;
    assert_eq!(
        status, 403,
        "no clinical authority refuses the decision: {body}"
    );
    assert_eq!(body["type"], json!("signoff_authority_required"), "{body}");
    fixture
        .seed_seat(reviewer_two_id, Some("research.output_signoff_clinical"))
        .await;
    let (status, body) = fixture
        .invoke_as(
            "approvals.decide",
            support::REVIEWER_TWO,
            json!({"approval_id": clinical_approval, "decision": "approve"}),
        )
        .await;
    assert_eq!(status, 200, "the clinical holder decides clinical: {body}");

    // Economic sign-off: a clinical-only holder is refused; a seated economic holder decides.
    let (status, body) = fixture
        .invoke(
            "research.output_signoff",
            json!({"output_id": output_id, "role": "economic"}),
        )
        .await;
    assert_eq!(status, 200, "economic sign-off opens: {body}");
    let economic_approval = output(&body)["approval_id"].clone();
    let (status, body) = fixture
        .invoke_as(
            "approvals.decide",
            support::REVIEWER_TWO,
            json!({"approval_id": economic_approval, "decision": "approve"}),
        )
        .await;
    assert_eq!(
        status, 403,
        "a clinical-only holder cannot decide economic: {body}"
    );
    assert_eq!(body["type"], json!("signoff_authority_required"), "{body}");
    fixture
        .seed_seat(reviewer_id, Some("research.output_signoff_economic"))
        .await;
    let (status, body) = fixture
        .invoke_as(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": economic_approval, "decision": "approve"}),
        )
        .await;
    assert_eq!(status, 200, "the economic holder decides economic: {body}");

    // Legal-governance sign-off: the seat is vacant, so the decider is refused position_vacant.
    let (status, body) = fixture
        .invoke(
            "research.output_signoff",
            json!({"output_id": output_id, "role": "legal_governance"}),
        )
        .await;
    assert_eq!(status, 200, "legal sign-off opens: {body}");
    let legal_approval = output(&body)["approval_id"].clone();
    let (status, body) = fixture
        .invoke_as(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": legal_approval, "decision": "approve"}),
        )
        .await;
    assert_eq!(status, 409, "the vacant legal seat refuses: {body}");
    assert_eq!(body["type"], json!("position_vacant"), "{body}");
}

/// R16-B — manifest build and snapshot verify accept the mutually exclusive `output_id` and
/// `evidence_snapshot_id` targets alongside `run_id`; a clean target verifies, drift is a
/// typed `409 snapshot_hash_mismatch` on snapshot verify and a reported mismatch on manifest
/// build.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn manifest_and_snapshot_verify_cover_output_and_evidence_snapshot() {
    let fixture = Fixture::activated("ahtapol").await;
    let (output_id, artifact_hash, html_document_id) =
        seed_verified_output(&fixture, "r16-verify").await;

    let (status, body) = fixture
        .invoke("research.manifest_build", json!({"output_id": output_id}))
        .await;
    assert_eq!(status, 200, "manifest_build output: {body}");
    let manifest = output(&body);
    assert_eq!(manifest["output_id"], json!(output_id));
    assert_eq!(manifest["verified"], json!(true));
    assert_eq!(manifest["matches"], json!(true));
    assert_eq!(manifest["artifact_hash"], json!(artifact_hash));
    assert!(
        manifest.get("mismatches").is_none(),
        "a clean verification omits the empty mismatch list: {manifest}"
    );

    let (status, body) = fixture
        .invoke("research.snapshot_verify", json!({"output_id": output_id}))
        .await;
    assert_eq!(status, 200, "snapshot_verify output: {body}");
    let verified = output(&body);
    assert_eq!(verified["output_id"], json!(output_id));
    assert_eq!(verified["intact"], json!(true));
    assert_eq!(verified["artifact_hash"], json!(artifact_hash));

    sqlx::query("UPDATE document SET body = 'tampered' WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.seeded.tenant_id)
        .bind(html_document_id)
        .execute(&fixture.pg.super_pool)
        .await
        .expect("tamper the output html document");
    let (status, body) = fixture
        .invoke("research.snapshot_verify", json!({"output_id": output_id}))
        .await;
    assert_eq!(status, 409, "drifted output snapshot is refused: {body}");
    assert_eq!(body["type"], json!("snapshot_hash_mismatch"), "{body}");
    let (status, body) = fixture
        .invoke("research.manifest_build", json!({"output_id": output_id}))
        .await;
    assert_eq!(status, 200, "manifest_build reports drift: {body}");
    let drifted = output(&body);
    assert_eq!(drifted["verified"], json!(false));
    assert_eq!(drifted["matches"], json!(false));
    assert!(
        !drifted["mismatches"]
            .as_array()
            .expect("mismatches")
            .is_empty(),
        "the mismatch list names the drift: {drifted}"
    );

    // Evidence snapshot targets.
    let (status, body) = fixture
        .invoke(
            "research.evidence_snapshot",
            json!({
                "protocol_version_id": fixture.protocol_version_id,
                "intended_use": "submission"
            }),
        )
        .await;
    assert_eq!(status, 201, "evidence_snapshot: {body}");
    let snapshot_id = output(&body)["id"]
        .as_str()
        .expect("snapshot id")
        .to_owned();
    let snapshot_hash = output(&body)["content_hash"].clone();
    let (status, body) = fixture
        .invoke(
            "research.manifest_build",
            json!({"evidence_snapshot_id": snapshot_id}),
        )
        .await;
    assert_eq!(status, 200, "manifest_build evidence snapshot: {body}");
    let snapshot_manifest = output(&body);
    assert_eq!(
        snapshot_manifest["evidence_snapshot_id"],
        json!(snapshot_id)
    );
    assert_eq!(snapshot_manifest["verified"], json!(true));
    assert_eq!(snapshot_manifest["snapshot_hash"], snapshot_hash);
    let (status, body) = fixture
        .invoke(
            "research.snapshot_verify",
            json!({"evidence_snapshot_id": snapshot_id}),
        )
        .await;
    assert_eq!(status, 200, "snapshot_verify evidence snapshot: {body}");
    assert_eq!(output(&body)["intact"], json!(true));
    assert_eq!(output(&body)["snapshot_hash"], snapshot_hash);

    let bad_snapshot: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence_snapshot
             (tenant_id, protocol_version_id, manifest, content_hash, member_count,
              created_by_kind)
         VALUES ($1, $2, $3, $4, 0, 'user') RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(fixture.protocol_version_id)
    .bind(json!({"schema": "conveyor.research.evidence_snapshot/1", "observations": [], "claims": [], "evidence": []}))
    .bind("1".repeat(64))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed a drifted snapshot");
    let (status, body) = fixture
        .invoke(
            "research.snapshot_verify",
            json!({"evidence_snapshot_id": bad_snapshot}),
        )
        .await;
    assert_eq!(status, 409, "drifted evidence snapshot refused: {body}");
    assert_eq!(body["type"], json!("snapshot_hash_mismatch"), "{body}");
    let (status, body) = fixture
        .invoke(
            "research.manifest_build",
            json!({"evidence_snapshot_id": bad_snapshot}),
        )
        .await;
    assert_eq!(status, 200, "manifest_build reports snapshot drift: {body}");
    assert_eq!(output(&body)["verified"], json!(false));
    assert_eq!(output(&body)["matches"], json!(false));

    // Exactly one target is required.
    let (status, body) = fixture
        .invoke(
            "research.manifest_build",
            json!({"run_id": Uuid::now_v7(), "output_id": output_id}),
        )
        .await;
    assert_eq!(status, 422, "two targets refused: {body}");
    let (status, body) = fixture.invoke("research.snapshot_verify", json!({})).await;
    assert_eq!(status, 422, "no target refused: {body}");
}

/// R16-B — `strategy.brand_fact_by_research` is the reverse read of
/// `strategy.brand_fact_research`: it lists the brand facts citing one research claim (with the
/// optional evidence filter), carrying the brand fact, its set/provenance and the identity's
/// approval context.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn strategy_brand_fact_by_research_returns_reverse_citations() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "strategy.set_create",
            ALICE,
            json!({"subject": "conveyor", "title": "Conveyor strategy"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.set_create: {body}");
    let set_id = output(&body)["id"].clone();
    let (status, body) = running
        .invoke(
            "strategy.brand_identity_set",
            ALICE,
            json!({
                "strategy_set_id": set_id.clone(),
                "name": "Conveyor",
                "voice": {"tone": "direct"},
                "visuals": {"logo": "conveyor-mark"},
                "narrative": "Governed delivery for owner-led product companies.",
                "perceived_value_index": {"candidate": true, "score": 0.72},
                "brand_facts": {
                    "palette": ["#0b3d2e", "#f4f1e8"],
                    "typography": ["Inter"],
                    "voice": {"required_terms": ["evidence"], "forbidden_terms": ["hype"]}
                },
                "brand_facts_provenance": {"source": "caller", "note": "recorded by the caller"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.brand_identity_set: {body}");
    let brand_fact_id = output(&body)["brand_fact_id"].clone();
    let approval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, 'research.claim.accept', 'gate', 'pending') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed approval");
    let claim_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_claim
             (tenant_id, kind, statement, assertion_basis, basis_text, content_hash,
              state, accepted_by, accepted_at, approval_id)
         VALUES ($1, 'finding', 'Accepted reverse finding.', 'expert_assertion',
                 'expert basis', $2, 'accepted', $3, now(), $4)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind("7".repeat(64))
    .bind(seeded.user_id)
    .bind(approval_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed accepted research claim");
    let (status, body) = running
        .invoke(
            "strategy.brand_fact_cite_research",
            ALICE,
            json!({
                "brand_fact_id": brand_fact_id.clone(),
                "research_claims": [{"claim_id": claim_id, "relation": "supports"}]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "cite research from brand fact: {body}");

    let (status, body) = running
        .invoke(
            "strategy.brand_fact_by_research",
            ALICE,
            json!({"claim_id": claim_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "brand_fact_by_research: {body}");
    let rows = output(&body)["brand_facts"]
        .as_array()
        .expect("brand_facts")
        .clone();
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row["id"], brand_fact_id);
    assert_eq!(row["strategy_set_id"], set_id);
    assert_eq!(row["subject"], json!("conveyor"));
    assert_eq!(row["set_title"], json!("Conveyor strategy"));
    assert!(row["brand_facts"].is_object(), "{row}");
    assert_eq!(row["provenance"]["source"], json!("caller"));
    assert_eq!(row["status"], json!("draft"));
    assert!(row["approval_id"].is_null(), "{row}");
    assert_eq!(row["research_claim_id"], json!(claim_id));
    assert_eq!(row["research_claim_state"], json!("accepted"));
    assert_eq!(row["relation"], json!("supports"));
    assert!(row["evidence_id"].is_null(), "{row}");

    // The evidence filter narrows to that evidence row; an unknown claim lists nothing.
    let (status, body) = running
        .invoke(
            "strategy.brand_fact_by_research",
            ALICE,
            json!({"claim_id": claim_id, "evidence_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "evidence-filtered read: {body}");
    assert_eq!(
        output(&body)["brand_facts"].as_array().map(Vec::len),
        Some(0)
    );
    let (status, body) = running
        .invoke(
            "strategy.brand_fact_by_research",
            ALICE,
            json!({"claim_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "unknown claim read: {body}");
    assert_eq!(
        output(&body)["brand_facts"].as_array().map(Vec::len),
        Some(0)
    );
}
