//! R20 of the research capability (conveyor#3423): the source-delta register action suites.
//!
//! `cargo test -p conveyor-actions --test integration research_r20`.
//!
//! @verify=R20.12 `research.reliability_compute` refuses a blinded screening with 409
//! `screening_blinded`, answers an empty appraisal report, validates its `kind` and `stage`
//! vocabulary, and 404s an unknown protocol version.

use crate::support;

use conveyor_domain::compare::content_hash;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

impl Fixture {
    async fn new(slug: &str) -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, slug, "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, TOKEN, input, None, None, None)
            .await
    }

    async fn seed_project(&self, key: &str) -> Uuid {
        let programme: Uuid = sqlx::query_scalar(
            "INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(format!("Programme {key}"))
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed programme");
        sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, programme_id)
             VALUES ($1, $2, 'Research project', $3) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(key)
        .bind(programme)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed project")
    }

    async fn seed_protocol_version(&self, project: Uuid, key: &str) -> Uuid {
        let definition = json!({"question": "Does it work?"});
        let protocol_id: Uuid = sqlx::query_scalar(
            "INSERT INTO research_protocol (tenant_id, key, title, project_id)
             VALUES ($1, $2, 'Research protocol', $3) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(key)
        .bind(project)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed protocol");
        let hash = content_hash(&definition);
        sqlx::query_scalar(
            "INSERT INTO research_protocol_version
                 (tenant_id, protocol_id, version_no, definition, content_hash, status)
             VALUES ($1, $2, 1, $3, $4, 'draft') RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(protocol_id)
        .bind(&definition)
        .bind(&hash)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed protocol version")
    }
}

/// R20.12 — the reliability action refuses a blinded screening, answers an empty appraisal
/// report, validates its vocabulary and 404s an unknown protocol version.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_reliability_action_refuses_blinded_screening_and_validates_input() {
    let fixture = Fixture::new("research-r20-reliability").await;
    let project = fixture.seed_project("reliability").await;
    let version = fixture.seed_protocol_version(project, "reliability").await;

    let (status, body) = fixture
        .invoke(
            "research.reliability_compute",
            json!({"protocol_version_id": version}),
        )
        .await;
    assert_eq!(status, 409, "a blinded screening is refused: {body}");
    assert_eq!(body["type"], "screening_blinded", "{body}");

    let (status, body) = fixture
        .invoke(
            "research.reliability_compute",
            json!({"protocol_version_id": version, "kind": "appraisal"}),
        )
        .await;
    assert_eq!(status, 200, "empty appraisal report: {body}");
    let out = output(&body);
    assert_eq!(out["kind"], "appraisal");
    assert_eq!(out["items"], 0);
    assert_eq!(out["raters"], 0);
    assert_eq!(out["pair_count"], 0);

    let (status, body) = fixture
        .invoke(
            "research.reliability_compute",
            json!({"protocol_version_id": version, "kind": "kappa"}),
        )
        .await;
    assert_eq!(status, 422, "an unknown kind is refused: {body}");

    let (status, body) = fixture
        .invoke(
            "research.reliability_compute",
            json!({"protocol_version_id": version, "kind": "appraisal", "stage": "chat"}),
        )
        .await;
    assert_eq!(status, 422, "an unknown stage is refused: {body}");

    let (status, body) = fixture
        .invoke(
            "research.reliability_compute",
            json!({"protocol_version_id": Uuid::now_v7(), "kind": "appraisal"}),
        )
        .await;
    assert_eq!(
        status, 404,
        "an unknown protocol version is not found: {body}"
    );
}

/// R20.5 — the locator resolve action reads a seeded evidence row, reports its typed selector
/// kind, the quoted-text digest match and the target hash resolution; an unknown id is 404.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_locator_resolve_action_round_trips_a_typed_selector() {
    use conveyor_store::research_evidence::quoted_text_digest;

    let fixture = Fixture::new("research-r20-locator").await;
    let hash = "ab".repeat(32);
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash)
         VALUES ($1, 'Guideline', $2) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(&hash)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed document");
    let quote = "The intervention reduced admissions.";
    let digest = quoted_text_digest(quote);
    let evidence_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence
             (tenant_id, document_id, locator, selector, quote, content_hash)
         VALUES ($1, $2, 'p. 4', $3, $4, $5) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(document_id)
    .bind(json!({"kind": "page", "page": 4, "quoted_text_digest": digest}))
    .bind(quote)
    .bind(&hash)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed evidence");

    let (status, body) = fixture
        .invoke(
            "research.locator_resolve",
            json!({"evidence_id": evidence_id}),
        )
        .await;
    assert_eq!(status, 200, "locator resolve: {body}");
    let out = output(&body);
    assert_eq!(out["selector_kind"], "page");
    assert_eq!(out["quoted_text_digest_matches"], true);
    assert_eq!(out["selector_valid"], true);
    assert_eq!(out["resolves"], true);
    assert_eq!(out["document_hash"], hash.as_str());

    let (status, body) = fixture
        .invoke(
            "research.locator_resolve",
            json!({"evidence_id": Uuid::now_v7()}),
        )
        .await;
    assert_eq!(status, 404, "an unknown evidence row is not found: {body}");
}

/// R20.3 — `research.analysis_spec` validates `use_mode`, and `research.analysis_decide`
/// validates its decision vocabulary and 404s an unknown run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_analysis_decide_action_validates_its_vocabulary_and_run() {
    let fixture = Fixture::new("research-r20-diagnostic").await;
    let project = fixture.seed_project("diagnostic").await;
    let hash = "ab".repeat(32);
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, title, content_hash)
         VALUES ($1, $2, 'Trial report', $3) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(project)
    .bind(&hash)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed document");

    let (status, body) = fixture
        .invoke(
            "research.analysis_spec",
            json!({
                "project_id": project,
                "method": "meta_analysis",
                "use_mode": "diagnostic",
                "parameters": {"studies": []},
                "inputs": [{"kind": "document", "id": document_id}]
            }),
        )
        .await;
    assert_eq!(status, 422, "an unknown use_mode is refused: {body}");

    let (status, body) = fixture
        .invoke(
            "research.analysis_spec",
            json!({
                "project_id": project,
                "method": "meta_analysis",
                "parameters": {"studies": []},
                "inputs": [{"kind": "document", "id": document_id}]
            }),
        )
        .await;
    assert_eq!(status, 200, "default use_mode: {body}");
    assert_eq!(output(&body)["use_mode"], "exploratory");

    let (status, body) = fixture
        .invoke(
            "research.analysis_decide",
            json!({"run_id": Uuid::now_v7(), "decision": "accepted"}),
        )
        .await;
    assert_eq!(status, 404, "an unknown run is not found: {body}");

    let (status, body) = fixture
        .invoke(
            "research.analysis_decide",
            json!({"run_id": Uuid::now_v7(), "decision": "approved"}),
        )
        .await;
    assert_eq!(status, 422, "an unknown decision is refused: {body}");
}

/// R20.4 — the withdraw and supersede actions validate their targets: an unknown output is
/// 404 and an output cannot supersede itself.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_output_withdraw_and_supersede_actions_validate_their_targets() {
    let fixture = Fixture::new("research-r20-output-lifecycle").await;
    let unknown = Uuid::now_v7();
    let (status, body) = fixture
        .invoke(
            "research.output_withdraw",
            json!({"output_id": unknown, "reason": "erratum"}),
        )
        .await;
    assert_eq!(status, 404, "an unknown output is not found: {body}");

    let (status, body) = fixture
        .invoke(
            "research.output_supersede",
            json!({"output_id": unknown, "successor_id": unknown}),
        )
        .await;
    assert_eq!(status, 422, "an output cannot supersede itself: {body}");
}

/// R20.16 — the extraction-acceptance and appraisal-judgement gate actions validate their
/// vocabulary, 404 an unknown target and open one pending human-only gate per target.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_acceptance_gate_actions_open_one_pending_gate_and_validate_inputs() {
    let fixture = Fixture::new("research-r20p-gates").await;
    let project = fixture.seed_project("acceptance").await;
    let version = fixture.seed_protocol_version(project, "acceptance").await;
    let hash = "cd".repeat(32);
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, title, content_hash)
         VALUES ($1, $2, 'Trial report', $3) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(project)
    .bind(&hash)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed document");
    let proposal_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_extraction_proposal
             (tenant_id, project_id, protocol_version_id, document_id, schema_key, fields, spans,
              method, model, prompt_version, input_hash, created_by_kind)
         VALUES ($1, $2, $3, $4, 'picots', '{\"population\":\"adults\"}'::jsonb,
                 '[{\"section\":\"methods\"}]'::jsonb, 'caller_supplied', '', '', $5, 'user')
         RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(project)
    .bind(version)
    .bind(document_id)
    .bind("cd".repeat(32))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed extraction proposal");
    let draft_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_appraisal_draft
             (tenant_id, project_id, protocol_version_id, target_kind, target_id, framework,
              judgements, rationale, method, model, prompt_version, created_by_kind)
         VALUES ($1, $2, $3, 'document', $4, 'rob', '{\"randomisation\":\"low\"}'::jsonb,
                 'sealed envelope', 'caller_supplied', '', '', 'user')
         RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(project)
    .bind(version)
    .bind(document_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed appraisal draft");

    // Unknown target is 404; an unknown decision is 422.
    let (status, body) = fixture
        .invoke(
            "research.extraction_accept",
            json!({"proposal_id": Uuid::now_v7(), "decision": "accepted"}),
        )
        .await;
    assert_eq!(status, 404, "unknown extraction proposal: {body}");
    let (status, body) = fixture
        .invoke(
            "research.extraction_accept",
            json!({"proposal_id": proposal_id, "decision": "maybe"}),
        )
        .await;
    assert_eq!(status, 422, "unknown decision: {body}");

    // Opening the gate twice returns the same pending gate.
    let (status, body) = fixture
        .invoke(
            "research.extraction_accept",
            json!({"proposal_id": proposal_id, "decision": "accepted", "note": "checked"}),
        )
        .await;
    assert_eq!(status, 200, "open the extraction gate: {body}");
    let approval_id = output(&body)["approval_id"].clone();
    assert_eq!(output(&body)["gate"], "research.extraction.accept");
    assert_eq!(
        output(&body)["target"],
        format!("research_extraction_proposal/{proposal_id}")
    );
    let (status, body) = fixture
        .invoke(
            "research.extraction_accept",
            json!({"proposal_id": proposal_id, "decision": "accepted", "note": "checked"}),
        )
        .await;
    assert_eq!(status, 200, "idempotent open: {body}");
    assert_eq!(output(&body)["approval_id"], approval_id);

    let (status, body) = fixture
        .invoke(
            "research.appraisal_judge",
            json!({"draft_id": Uuid::now_v7(), "decision": "accepted"}),
        )
        .await;
    assert_eq!(status, 404, "unknown appraisal draft: {body}");
    let (status, body) = fixture
        .invoke(
            "research.appraisal_judge",
            json!({"draft_id": draft_id, "decision": "rejected", "note": "re-appraise"}),
        )
        .await;
    assert_eq!(status, 200, "open the appraisal gate: {body}");
    assert_eq!(output(&body)["gate"], "research.appraisal.judge");
    assert_eq!(
        output(&body)["target"],
        format!("research_appraisal_draft/{draft_id}")
    );
}

/// R20.17 — the contradiction report 404s an unknown protocol version; the verification pass
/// validates its items and 404s an unknown evidence row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_contradiction_and_verification_actions_validate_inputs() {
    let fixture = Fixture::new("research-r20-q").await;
    let project = fixture.seed_project("verification").await;
    let version = fixture.seed_protocol_version(project, "verification").await;

    let (status, body) = fixture
        .invoke(
            "research.contradictions",
            json!({"protocol_version_id": Uuid::now_v7()}),
        )
        .await;
    assert_eq!(status, 404, "unknown protocol version: {body}");
    let (status, body) = fixture
        .invoke(
            "research.contradictions",
            json!({"protocol_version_id": version}),
        )
        .await;
    assert_eq!(status, 200, "no contradictions: {body}");
    assert_eq!(output(&body)["pairs"].as_array().map(Vec::len), Some(0));

    let (status, body) = fixture
        .invoke(
            "research.verification_run",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "items": [],
                "evidence_ids": []
            }),
        )
        .await;
    assert_eq!(status, 422, "an empty item list is refused: {body}");
    let (status, body) = fixture
        .invoke(
            "research.verification_run",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "items": [{"question": "q", "answer": "a", "locators": []}],
                "evidence_ids": [Uuid::now_v7()]
            }),
        )
        .await;
    assert_eq!(status, 404, "unknown evidence row: {body}");
}

/// R20.18 — the hash-profile actions return the released profile with its fixtures, verify a
/// canonical value against its expected hash and refuse an unknown profile.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_hash_profile_actions_report_the_profile_and_verify_a_hash() {
    let fixture = Fixture::new("research-r20-r-hash").await;

    let (status, body) = fixture.invoke("research.hash_profile_get", json!({})).await;
    assert_eq!(status, 200, "hash profile get: {body}");
    let out = output(&body);
    assert_eq!(out["id"], "conveyor.research.canonical_hash");
    assert_eq!(out["version"], 1);
    assert_eq!(out["algorithm"], "sha256");
    assert_eq!(
        out["fixtures"].as_array().map(Vec::len),
        Some(6),
        "the six conformance fixtures"
    );
    assert_eq!(out["profile_hash"].as_str().map(str::len), Some(64));

    let (status, body) = fixture
        .invoke(
            "research.hash_profile_verify",
            json!({
                "value": {"b": 2, "a": 1},
                "expected_hash": "43258cff783fe7036d8a43033f830adfc60ec037382473548ac742b888292777"
            }),
        )
        .await;
    assert_eq!(status, 200, "hash profile verify: {body}");
    let out = output(&body);
    assert_eq!(out["verified"], true);
    assert_eq!(out["matches"], true);
    assert_eq!(
        out["sha256"],
        "43258cff783fe7036d8a43033f830adfc60ec037382473548ac742b888292777"
    );
    assert_eq!(out["conformance_fixtures"], 6);

    let (status, body) = fixture
        .invoke(
            "research.hash_profile_verify",
            json!({"value": {"b": 2, "a": 1}, "expected_hash": "0".repeat(64)}),
        )
        .await;
    assert_eq!(status, 200, "a mismatched hash still answers: {body}");
    assert_eq!(output(&body)["verified"], false);
    assert_eq!(output(&body)["matches"], false);

    let (status, body) = fixture
        .invoke(
            "research.hash_profile_verify",
            json!({"value": {}, "profile_id": "other.profile"}),
        )
        .await;
    assert_eq!(status, 422, "an unknown profile is refused: {body}");
}

/// R20-AUDIT-5 — an analysis spec that names an observation (or claim) input resolves the
/// underlying evidence rights transitively: a `process: false` evidence row refuses the spec
/// through its observation even though the observation itself carries no snapshot.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_indirect_observation_analysis_input_checks_the_evidence_rights() {
    let fixture = Fixture::new("research-r20-audit-indirect-rights").await;
    let project = fixture.seed_project("indirect").await;
    let hash = "ab".repeat(32);
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, title, content_hash)
         VALUES ($1, $2, 'Restricted report', $3) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(project)
    .bind(&hash)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed document");
    let evidence_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence
             (tenant_id, document_id, locator, selector, quote, content_hash, rights)
         VALUES ($1, $2, 'p. 1', '{\"page\":1}'::jsonb, 'Quote.', $3,
                 '{\"store\":true,\"process\":false}'::jsonb)
         RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(document_id)
    .bind(&hash)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed evidence");
    let observation_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_observation
             (tenant_id, evidence_id, subject, field, value, content_hash, state)
         VALUES ($1, $2, 'intervention', 'mortality', '0.8'::jsonb, $3, 'proposed')
         RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(evidence_id)
    .bind("cd".repeat(32))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed observation");
    let (status, body) = fixture
        .invoke(
            "research.analysis_spec",
            json!({
                "project_id": project,
                "method": "meta_analysis",
                "parameters": {"studies": []},
                "inputs": [{"kind": "research_observation", "id": observation_id}]
            }),
        )
        .await;
    assert_eq!(
        status, 409,
        "an indirect observation input resolves the evidence rights: {body}"
    );
    assert_eq!(body["type"], json!("rights_denied"), "{body}");
}

/// R20.13 — `research.provenance_set` records a JSON-pointer field provenance with a typed
/// absence and a completeness claim, `research.provenance_get` reads it back by target, and
/// malformed input is refused with 422 before any write.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn provenance_actions_record_and_read_typed_absence() {
    let fixture = Fixture::new("research-r20-provenance").await;
    let project = fixture.seed_project("provenance").await;
    let version = fixture.seed_protocol_version(project, "provenance").await;
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash)
         VALUES ($1, 'Guideline', $2) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind("ef".repeat(32))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed document");
    let evidence_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence
             (tenant_id, document_id, locator, selector, quote, content_hash)
         VALUES ($1, $2, 'p. 4', '{}'::jsonb, 'quote', $3) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(document_id)
    .bind("ab".repeat(32))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed evidence");

    let (status, body) = fixture
        .invoke(
            "research.provenance_set",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "target_kind": "evidence",
                "target_id": evidence_id,
                "field_path": "/population/size",
                "presence": "absent",
                "absence_reason": "not_reported",
                "completeness": "partial",
                "evidence_id": evidence_id,
                "locator": {"page": 4},
            }),
        )
        .await;
    assert_eq!(status, 201, "provenance_set: {body}");
    let out = output(&body);
    assert_eq!(out["field_path"], json!("/population/size"));
    assert_eq!(out["presence"], json!("absent"));
    assert_eq!(out["absence_reason"], json!("not_reported"));
    assert_eq!(out["completeness"], json!("partial"));
    let provenance_id = out["id"].as_str().expect("provenance id").to_owned();

    let (status, got) = fixture
        .invoke(
            "research.provenance_get",
            json!({"provenance_id": provenance_id}),
        )
        .await;
    assert_eq!(status, 200, "provenance_get by id: {got}");
    assert_eq!(output(&got)["rows"][0]["id"], json!(provenance_id));

    let (status, listed) = fixture
        .invoke(
            "research.provenance_get",
            json!({"target_kind": "evidence", "target_id": evidence_id}),
        )
        .await;
    assert_eq!(status, 200, "provenance_get by target: {listed}");
    assert_eq!(output(&listed)["rows"].as_array().map(Vec::len), Some(1));

    for (label, input) in [
        ("absence without a reason", json!({"presence": "absent"})),
        (
            "pointer without a leading slash",
            json!({"presence": "present", "field_path": "population"}),
        ),
        (
            "unknown completeness",
            json!({"presence": "present", "completeness": "full"}),
        ),
        (
            "non-object locator",
            json!({"presence": "present", "locator": [1, 2]}),
        ),
    ] {
        let mut full = json!({
            "project_id": project,
            "protocol_version_id": version,
            "target_kind": "evidence",
            "target_id": evidence_id,
        });
        for (k, v) in input.as_object().expect("object") {
            full[k] = v.clone();
        }
        let (status, refused) = fixture.invoke("research.provenance_set", full).await;
        assert_eq!(status, 422, "{label} is refused: {refused}");
    }
}

/// R20.14 — observation and claim actions carry the half-open valid-time and knowledge-time
/// intervals, refuse a reversed interval with 422, and the list actions filter by `as_of` and
/// `valid_at`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn bitemporal_actions_round_trip_and_filter_by_as_of() {
    let fixture = Fixture::new("research-r20-bitemporal").await;
    let project = fixture.seed_project("bitemporal").await;
    let version = fixture.seed_protocol_version(project, "bitemporal").await;
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, content_hash)
         VALUES ($1, 'Guideline', $2) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind("ee".repeat(32))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed document");
    let evidence_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_evidence
             (tenant_id, document_id, locator, selector, quote, content_hash)
         VALUES ($1, $2, 'p. 2', '{}'::jsonb, 'quote', $3) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(document_id)
    .bind("ac".repeat(32))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed evidence");

    let (status, body) = fixture
        .invoke(
            "research.observation_propose",
            json!({
                "protocol_version_id": version,
                "evidence_id": evidence_id,
                "subject": "mortality",
                "field": "rate",
                "value": {"value": 0.8},
                "valid_from": "2026-01-01T00:00:00Z",
                "valid_to": "2026-06-01T00:00:00Z",
                "known_from": "2026-02-01T00:00:00Z",
            }),
        )
        .await;
    assert_eq!(status, 201, "observation_propose with interval: {body}");
    let out = output(&body);
    assert_eq!(out["valid_from"], json!("2026-01-01T00:00:00Z"));
    assert_eq!(out["valid_to"], json!("2026-06-01T00:00:00Z"));
    assert_eq!(out["known_from"], json!("2026-02-01T00:00:00Z"));
    assert!(out.get("known_to").is_none() || out["known_to"].is_null());

    let (status, refused) = fixture
        .invoke(
            "research.observation_propose",
            json!({
                "protocol_version_id": version,
                "evidence_id": evidence_id,
                "subject": "mortality",
                "field": "rate",
                "value": {"value": 0.7},
                "valid_from": "2026-06-01T00:00:00Z",
                "valid_to": "2026-01-01T00:00:00Z",
            }),
        )
        .await;
    assert_eq!(status, 422, "a reversed interval is refused: {refused}");

    let (status, before) = fixture
        .invoke(
            "research.observation_list",
            json!({
                "protocol_version_id": version,
                "as_of": "2026-01-15T00:00:00Z",
            }),
        )
        .await;
    assert_eq!(status, 200, "list before known_from: {before}");
    assert_eq!(
        output(&before)["observations"].as_array().map(Vec::len),
        Some(0)
    );

    let (status, known) = fixture
        .invoke(
            "research.observation_list",
            json!({
                "protocol_version_id": version,
                "as_of": "2026-03-01T00:00:00Z",
                "valid_at": "2026-05-31T23:59:59Z",
            }),
        )
        .await;
    assert_eq!(status, 200, "list known and valid: {known}");
    assert_eq!(
        output(&known)["observations"].as_array().map(Vec::len),
        Some(1)
    );

    let (status, after) = fixture
        .invoke(
            "research.observation_list",
            json!({
                "protocol_version_id": version,
                "valid_at": "2026-07-01T00:00:00Z",
            }),
        )
        .await;
    assert_eq!(status, 200, "list after valid_to: {after}");
    assert_eq!(
        output(&after)["observations"].as_array().map(Vec::len),
        Some(0)
    );

    let (status, refused) = fixture
        .invoke(
            "research.observation_list",
            json!({"as_of": "not-a-timestamp"}),
        )
        .await;
    assert_eq!(status, 422, "a malformed as_of is refused: {refused}");
}

/// R20.11 — a source registers with its authority-verification level and the surveillance
/// check action reports change on a gone (404) source without withdrawing it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn surveillance_check_action_reports_change_without_withdrawing() {
    let fixture = Fixture::new("research-r20-surveillance").await;

    let (status, body) = fixture
        .invoke(
            "research.source_register",
            json!({
                "kind": "guideline",
                "title": "National guideline",
                "rights": {"store": true, "process": true, "display": true},
                "authority_level": "primary",
            }),
        )
        .await;
    assert_eq!(status, 201, "source_register with authority level: {body}");
    let out = output(&body);
    assert_eq!(out["authority_level"], json!("primary"));
    let source_id = out["id"].as_str().expect("source id").to_owned();

    let (status, refused) = fixture
        .invoke(
            "research.source_register",
            json!({
                "kind": "guideline",
                "title": "Unknown authority",
                "authority_level": "trusted",
            }),
        )
        .await;
    assert_eq!(
        status, 422,
        "an unknown authority level is refused: {refused}"
    );

    let first_hash = "a1".repeat(32);
    let (status, first) = fixture
        .invoke(
            "research.surveillance_check",
            json!({
                "research_source_id": source_id,
                "outcome": "unchanged",
                "http_status": 200,
                "content_hash": first_hash,
            }),
        )
        .await;
    assert_eq!(status, 201, "first surveillance check: {first}");
    assert_eq!(output(&first)["change_detected"], json!(false));
    assert_eq!(output(&first)["withdrawn"], json!(false));

    let (status, gone) = fixture
        .invoke(
            "research.surveillance_check",
            json!({
                "research_source_id": source_id,
                "outcome": "gone",
                "http_status": 404,
                "detail": "HTTP 404",
            }),
        )
        .await;
    assert_eq!(status, 201, "gone surveillance check: {gone}");
    assert_eq!(output(&gone)["change_detected"], json!(true));
    assert_eq!(output(&gone)["withdrawn"], json!(false));
    assert_eq!(output(&gone)["previous_hash"], json!(first_hash));

    let (status, source) = fixture
        .invoke("research.source_get", json!({"source_id": source_id}))
        .await;
    assert_eq!(status, 200, "the source is not withdrawn: {source}");
    assert_eq!(output(&source)["authority_level"], json!("primary"));

    let (status, refused) = fixture
        .invoke(
            "research.surveillance_check",
            json!({"research_source_id": source_id, "outcome": "withdrawn"}),
        )
        .await;
    assert_eq!(status, 422, "an unknown outcome is refused: {refused}");
}

/// R20-AUDIT-14 — retrying `research.source_capture` on the same hash-pinned document and
/// locator reuses the existing evidence row instead of appending a duplicate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn source_capture_retry_reuses_the_existing_evidence_row() {
    let fixture = Fixture::new("research-r20-audit-14").await;
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, body, content_hash)
         VALUES ($1, 'Captured page', 'Extracted page text', $2) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind("ad".repeat(32))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed document");

    let input = json!({
        "document_id": document_id,
        "locators": [{"page": 3}],
    });
    let (status, first) = fixture
        .invoke("research.source_capture", input.clone())
        .await;
    assert_eq!(status, 201, "first source_capture: {first}");
    let first_ids = output(&first)["evidence_ids"].clone();
    assert_eq!(first_ids.as_array().map(Vec::len), Some(1));

    let (status, second) = fixture.invoke("research.source_capture", input).await;
    assert_eq!(status, 201, "retry source_capture: {second}");
    assert_eq!(
        output(&second)["evidence_ids"],
        first_ids,
        "the retry reuses the evidence row"
    );

    let evidence_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM research_evidence WHERE tenant_id = $1 AND document_id = $2",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(document_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("count evidence");
    assert_eq!(
        evidence_count, 1,
        "one evidence row after two identical captures"
    );
}
