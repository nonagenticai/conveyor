//! R17-B (#3423) — action-side profile vocabulary enforcement: mapping proposals obey the
//! pinned profile's `claim_kinds`, protocol versions obey the pinned `outcome` schema, corpus
//! membership and evidence captures obey the pinned `source_kinds` vocabulary, and analysis
//! methods resolve through ANY enabled+installed providing pack.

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

    async fn seed_source(&self, kind: &str, title: &str, hash_byte: &str) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO research_source (tenant_id, kind, title, content_hash)
             VALUES ($1, $2, $3, $4) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(kind)
        .bind(title)
        .bind(hash_byte.repeat(64))
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed research source")
    }
}

/// @verify=R17.2 a mapping proposal is a `research_claim(kind = "mapping")`: a pinned profile
/// whose `claim_kinds` does not declare `mapping` refuses it (422 `invalid_value`), while a
/// profile that declares it (the legal profile) accepts the same proposal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mapping_propose_enforces_the_pinned_claim_kinds() {
    let business = Fixture::activated("business").await;
    let (status, body) = business
        .invoke(
            "research.mapping_propose",
            json!({
                "protocol_version_id": business.protocol_version_id,
                "statement": "A mapping on a profile that forbids mappings.",
                "assertion_basis": "expert_assertion",
                "basis_text": "expert",
                "from_vocabulary": "term",
                "from_code": "A",
                "to_vocabulary": "term",
                "to_code": "B",
                "relation": "exact",
                "method": "manual",
                "confidence": 0.8
            }),
        )
        .await;
    assert_eq!(
        status, 422,
        "the business profile does not declare the mapping claim kind: {body}"
    );
    assert_eq!(body["errors"][0]["code"], json!("invalid_value"), "{body}");
    assert!(body.to_string().contains("mapping"), "{body}");

    let legal = Fixture::activated("legal").await;
    let (status, body) = legal
        .invoke(
            "research.mapping_propose",
            json!({
                "protocol_version_id": legal.protocol_version_id,
                "statement": "An accepted exact mapping on the legal profile.",
                "assertion_basis": "expert_assertion",
                "basis_text": "expert",
                "from_vocabulary": "term",
                "from_code": "A",
                "to_vocabulary": "term",
                "to_code": "B",
                "relation": "exact",
                "method": "manual",
                "confidence": 0.8
            }),
        )
        .await;
    assert_eq!(
        status, 201,
        "the legal profile declares the mapping claim kind: {body}"
    );
}

/// @verify=R17.2 a protocol version that declares its `outcome` object is held to the pinned
/// profile's `outcome` schema: the legal profile requires a `findings` array.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn protocol_version_outcome_is_validated_by_the_pinned_profile() {
    let fixture = Fixture::activated("legal").await;
    let protocol_id: Uuid = sqlx::query_scalar(
        "SELECT protocol_id FROM research_protocol_version WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(fixture.protocol_version_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("the protocol of the starter version");
    let base = json!({
        "question": {"normative_question": "Which rule applies?", "jurisdiction": "PL"},
        "eligibility": {"include": [], "exclude": []}
    });
    let mut malformed = base.clone();
    malformed["outcome"] = json!({"findings": "not an array"});
    let (status, body) = fixture
        .invoke(
            "research.protocol_version",
            json!({"protocol_id": protocol_id, "definition": malformed}),
        )
        .await;
    assert_eq!(
        status, 422,
        "an outcome outside the pinned profile schema is refused: {body}"
    );
    assert_eq!(body["errors"][0]["code"], json!("invalid_value"), "{body}");

    let mut conforming = base;
    conforming["outcome"] = json!({"findings": ["the rule applies"]});
    let (status, body) = fixture
        .invoke(
            "research.protocol_version",
            json!({"protocol_id": protocol_id, "definition": conforming}),
        )
        .await;
    assert_eq!(status, 201, "a conforming outcome is accepted: {body}");
}

/// @verify=R17.2 corpus membership and evidence capture hold a linked research source to the
/// pinned profile's closed `source_kinds` vocabulary: the legal profile accepts `statute` and
/// refuses `market_report`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn corpus_and_evidence_enforce_the_pinned_source_kinds() {
    let fixture = Fixture::activated("legal").await;
    let (status, body) = fixture
        .invoke(
            "research.corpus_create",
            json!({
                "key": "r17-legal-corpus",
                "title": "R17 legal corpus",
                "project_id": fixture.project_id
            }),
        )
        .await;
    assert_eq!(status, 201, "corpus_create: {body}");
    let corpus_id = output(&body)["corpus"]["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .expect("corpus id");

    let disallowed = fixture
        .seed_source("market_report", "A market report", "a")
        .await;
    let (status, body) = fixture
        .invoke(
            "research.corpus_add",
            json!({"corpus_id": corpus_id, "research_source_id": disallowed}),
        )
        .await;
    assert_eq!(
        status, 422,
        "a source kind outside the legal profile vocabulary is refused: {body}"
    );
    assert_eq!(body["errors"][0]["code"], json!("invalid_value"), "{body}");
    assert!(body.to_string().contains("market_report"), "{body}");

    let (status, body) = fixture
        .invoke(
            "research.evidence_capture",
            json!({
                "research_source_id": disallowed,
                "project_id": fixture.project_id,
                "locator": "p. 1",
                "quote": "quoted text"
            }),
        )
        .await;
    assert_eq!(
        status, 422,
        "evidence capture over a source outside the pinned vocabulary is refused: {body}"
    );
    assert_eq!(body["errors"][0]["code"], json!("invalid_value"), "{body}");

    let allowed = fixture.seed_source("statute", "A statute", "b").await;
    let (status, body) = fixture
        .invoke(
            "research.corpus_add",
            json!({"corpus_id": corpus_id, "research_source_id": allowed}),
        )
        .await;
    assert_eq!(
        status, 201,
        "a declared legal source kind is accepted: {body}"
    );
    let (status, body) = fixture
        .invoke(
            "research.evidence_capture",
            json!({
                "research_source_id": allowed,
                "project_id": fixture.project_id,
                "locator": "p. 2",
                "quote": "quoted statute text"
            }),
        )
        .await;
    assert_eq!(status, 201, "evidence over a declared source kind: {body}");
}

/// @verify=R17.2 pack entitlement resolves through ANY providing pack: the CS profile enables
/// evidence-synthesis (which now also provides `experiment`) and not market-research, so an
/// activated CS project admits an `experiment` spec.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cs_profile_admits_experiment_through_evidence_synthesis() {
    let fixture = Fixture::activated("cs").await;
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash)
         VALUES ($1, 'R17 CS experiment input', $2) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind("9".repeat(64))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed document");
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
        "evidence-synthesis provides experiment for the CS profile: {body}"
    );
}
