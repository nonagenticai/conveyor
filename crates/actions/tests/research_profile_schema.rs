//! R13-D (#3423) — profile schema enforcement on the two research tools: a project pinned to
//! a profile version whose definition declares extraction schemas and appraisal frameworks has
//! `research.extract_propose` and `research.appraise_draft` held to them.
//!
//! @verify=R13.4 an extraction proposal against a pinned profile's extraction schema is
//! refused (422) when a required field is missing, mistyped, undeclared or the schema key is
//! unknown; an appraisal draft is refused (422) when its framework is outside the pinned
//! profile's declared appraisal frameworks.

use crate::support;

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
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        conveyor_store::seed_organisation::seed_research_activation(
            &pg.super_pool,
            "dev-a",
            "business",
        )
        .await
        .expect("activate the business consumer");
        let project_id: Uuid = sqlx::query_scalar(
            "SELECT id FROM project WHERE tenant_id = $1 AND key = 'research-business'",
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the starter business research project");
        let protocol_version_id: Uuid = sqlx::query_scalar(
            "SELECT v.id FROM research_protocol_version v
               JOIN research_protocol p ON p.tenant_id = v.tenant_id AND p.id = v.protocol_id
              WHERE v.tenant_id = $1 AND p.key = 'research-business-protocol'
              ORDER BY v.version_no ASC LIMIT 1",
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the starter protocol version");
        let document_id: Uuid = sqlx::query_scalar(
            "INSERT INTO document (tenant_id, title, content_hash)
             VALUES ($1, 'Market report', $2) RETURNING id",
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
