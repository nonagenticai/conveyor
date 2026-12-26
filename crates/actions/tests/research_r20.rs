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
    assert_eq!(status, 200, "first source_capture: {first}");
    let first_ids = output(&first)["evidence_ids"].clone();
    assert_eq!(first_ids.as_array().map(Vec::len), Some(1));

    let (status, second) = fixture.invoke("research.source_capture", input).await;
    assert_eq!(status, 200, "retry source_capture: {second}");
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

/// R20-AUDIT-4 — `research.source_resolve` refuses to disclose a matching source whose rights
/// snapshot forbids display: the dedupe path answers 409 `rights_denied` and does not leak the
/// matching row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn source_resolve_refuses_to_disclose_a_display_denied_match() {
    let fixture = Fixture::new("research-r20-audit-resolve-display").await;
    let hidden = "https://example.org/hidden-source";
    let source_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_source (tenant_id, kind, title, content_hash, rights, meta)
         VALUES ($1, 'web_page', 'Hidden source', $2, '{\"display\": false}'::jsonb,
                 jsonb_build_object('url', $3))
         RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind("1a".repeat(32))
    .bind(hidden)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed hidden source");
    let (status, body) = fixture
        .invoke("research.source_resolve", json!({"identifier": hidden}))
        .await;
    assert_eq!(
        status, 409,
        "a display-denied match is not disclosed: {body}"
    );
    assert_eq!(body["type"], json!("rights_denied"), "{body}");
    assert!(
        body.get("output").is_none(),
        "the refusal carries no source view: {body}"
    );
    assert!(
        !body.to_string().contains("Hidden source"),
        "the refusal does not leak the matching source title: {body}"
    );
    let _ = source_id;
}

/// R20-AUDIT-6 — unblinding and adjudicating a screening conflict are a person's decision: an
/// agent or service principal is refused 403 `screening_requires_human`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn screening_unblind_and_adjudicate_refuse_machine_principals() {
    use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
    use conveyor_auth::Role;

    let fixture = Fixture::new("research-r20-audit-screening-human").await;
    let tenant = fixture.seeded.tenant;
    let actor = fixture.seeded.user_id;
    let cases = [
        (
            "research.screen_unblind",
            json!({
                "conflict_id": Uuid::now_v7(),
                "adjudicator_position_id": Uuid::now_v7(),
                "reason": "adjudication"
            }),
        ),
        (
            "research.screen_adjudicate",
            json!({
                "conflict_id": Uuid::now_v7(),
                "adjudicator_position_id": Uuid::now_v7(),
                "decision": "include",
                "rationale": "looked at the conflict"
            }),
        ),
    ];
    for (action, input) in cases {
        for kind in ["agent", "service"] {
            // A machine channel carrying an explicit grant for this action still cannot
            // unblind or adjudicate: the handler refuses a non-user principal.
            let mut overrides = std::collections::BTreeMap::new();
            overrides.insert(action.to_owned(), true);
            let request = InvokeRequest {
                action: action.to_owned(),
                input: input.clone(),
                precondition: None,
                idempotency_key: None,
                approval_id: None,
                actor_id: actor,
                actor_kind: kind.to_owned(),
                role: Role::KataExecutor,
                policy: Default::default(),
                authority: Authority::Channel(conveyor_auth::ChannelAuthority::new(
                    "mcp", None, overrides,
                )),
                credential_alias: None,
                request_id: Some(format!("rid-{action}-{kind}")),
                trace_id: Some(format!("trace-{action}-{kind}")),
                depth: 0,
                app_key: "conveyor-test".to_owned(),
                usage: None,
            };
            let error = invoke(&fixture.pg.runtime, registry(), tenant, request)
                .await
                .expect_err("a machine principal cannot unblind or adjudicate");
            assert_eq!(error.code, "screening_requires_human", "{action} as {kind}");
            assert_eq!(
                status_of(&error),
                403,
                "{action} as {kind}: {}",
                error.detail
            );
        }
    }
}

fn status_of(error: &conveyor_actions::ActionError) -> u16 {
    error.status
}

/// R20-AUDIT-7 — another member's unblinded conflict stays blinded until the screening is
/// completed: only the member who unblinded it, or the holder of the unblinding seat, sees its
/// decisions; once the screening is complete everyone sees them.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unblinded_conflict_decisions_are_visible_only_to_its_unblinder_and_seat() {
    use conveyor_store::begin_scoped;
    use conveyor_store::research_protocol::{
        NewResearchProtocol, NewResearchProtocolVersion, apply_protocol_lock_tx,
        protocol_create_tx, protocol_version_create_tx,
    };
    use conveyor_store::research_screening::{
        NewScreeningAdjudication, NewScreeningAssignment, NewScreeningDecision,
        NewScreeningUnblind, apply_screening_complete_tx, assignment_assign_tx,
        conflict_adjudicate_tx, conflict_list_tx, conflict_unblind_tx, decision_decide_tx,
    };
    use conveyor_store::research_source::{NewResearchSource, source_register_tx};

    let fixture = Fixture::new("research-r20-audit-visibility").await;
    let tenant = fixture.seeded.tenant;
    let tenant_id = fixture.seeded.tenant_id;
    let alice = fixture.seeded.user_id;

    async fn seed_member(pg: &support::Pg, tenant_id: Uuid, login: &str, name: &str) -> Uuid {
        let user: Uuid = sqlx::query_scalar(
            "INSERT INTO app_user (oidc_subject, email, display_name) VALUES ($1, $2, $3)
             ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
             DO UPDATE SET display_name = excluded.display_name
             RETURNING id",
        )
        .bind(format!("dev:{login}"))
        .bind(format!("{login}@dev.invalid"))
        .bind(name)
        .fetch_one(&pg.super_pool)
        .await
        .expect("seed member");
        sqlx::query(
            "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
             ON CONFLICT (tenant_id, user_id) DO NOTHING",
        )
        .bind(tenant_id)
        .bind(user)
        .execute(&pg.super_pool)
        .await
        .expect("seed membership");
        user
    }
    async fn seed_line_seat(
        pg: &support::Pg,
        tenant_id: Uuid,
        title: &str,
        holder: Uuid,
        parent: Option<Uuid>,
    ) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO position
                 (tenant_id, chain, scope_kind, parent_position_id, holder_user_id, title)
             VALUES ($1, 'line', 'tenant', $2, $3, $4)
             RETURNING id",
        )
        .bind(tenant_id)
        .bind(parent)
        .bind(holder)
        .bind(title)
        .fetch_one(&pg.super_pool)
        .await
        .expect("seed seat")
    }

    let bob = seed_member(&fixture.pg, tenant_id, "bob", "Bob").await;
    let carol = seed_member(&fixture.pg, tenant_id, "carol", "Carol").await;
    let seat_a = seed_line_seat(&fixture.pg, tenant_id, "Reviewer A", alice, None).await;
    let seat_b = seed_line_seat(&fixture.pg, tenant_id, "Reviewer B", bob, Some(seat_a)).await;
    let seat_adv = seed_line_seat(&fixture.pg, tenant_id, "Adjudicator", carol, Some(seat_b)).await;
    let lock_approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, 'research.protocol.lock', 'gate', 'approved') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed lock approval");
    let screening_definition = json!({
        "question": {"population": "adults", "intervention": "screening programme"},
        "screening": {"reviewers_required": 2, "exclusion_reasons": ["not_population"]}
    });

    let mut tx = begin_scoped(&fixture.pg.runtime, tenant)
        .await
        .expect("scope");
    let protocol = protocol_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocol {
            key: "r20-audit-visibility".to_owned(),
            title: "R20 audit visibility protocol".to_owned(),
            description: String::new(),
            project_id: None,
            meta: json!({}),
            created_by: Some(alice),
        },
    )
    .await
    .expect("create protocol");
    let version = protocol_version_create_tx(
        &mut tx,
        tenant,
        &NewResearchProtocolVersion {
            protocol_id: protocol.id,
            definition: screening_definition,
            created_by: Some(alice),
        },
    )
    .await
    .expect("create protocol version");
    apply_protocol_lock_tx(&mut tx, tenant, version.id, lock_approval, Some(alice))
        .await
        .expect("lock protocol version");
    let source = source_register_tx(
        &mut tx,
        tenant,
        &NewResearchSource {
            kind: "report".to_owned(),
            title: "R20 visibility trial".to_owned(),
            authors: json!([]),
            year: Some(2025),
            meta: json!({}),
            rights: json!({}),
            origin: json!({}),
            source_id: None,
            document_id: None,
            created_by: Some(alice),
            authority_level: None,
        },
    )
    .await
    .expect("register source")
    .id;
    let assign_a = assignment_assign_tx(
        &mut tx,
        tenant,
        &NewScreeningAssignment {
            protocol_version_id: version.id,
            source_id: source,
            stage: "title_abstract".to_owned(),
            round_number: 1,
            reviewer_position_id: seat_a,
            assigned_by: Some(alice),
        },
    )
    .await
    .expect("assign A")
    .id;
    let assign_b = assignment_assign_tx(
        &mut tx,
        tenant,
        &NewScreeningAssignment {
            protocol_version_id: version.id,
            source_id: source,
            stage: "title_abstract".to_owned(),
            round_number: 1,
            reviewer_position_id: seat_b,
            assigned_by: Some(alice),
        },
    )
    .await
    .expect("assign B")
    .id;
    decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assign_a,
            decision: "include".to_owned(),
            reason_code: String::new(),
            rationale: "included".to_owned(),
            decided_by_user_id: Some(alice),
            decided_by_kind: "user".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await
    .expect("alice includes");
    decision_decide_tx(
        &mut tx,
        tenant,
        &NewScreeningDecision {
            assignment_id: assign_b,
            decision: "exclude".to_owned(),
            reason_code: "not_population".to_owned(),
            rationale: "excluded".to_owned(),
            decided_by_user_id: Some(bob),
            decided_by_kind: "user".to_owned(),
            supersedes_decision_id: None,
        },
    )
    .await
    .expect("bob excludes");
    let conflict = conflict_list_tx(&mut tx, tenant, version.id, Some("open"))
        .await
        .expect("list conflicts")
        .into_iter()
        .next()
        .expect("one open conflict");
    tx.commit().await.expect("commit fixture");

    let mut tx = begin_scoped(&fixture.pg.runtime, tenant)
        .await
        .expect("scope unblind");
    conflict_unblind_tx(
        &mut tx,
        tenant,
        &NewScreeningUnblind {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_adv,
            actor: Some(carol),
            reason: "adjudication".to_owned(),
        },
    )
    .await
    .expect("carol unblinds to her seat");
    tx.commit().await.expect("commit unblind");

    // Alice (reviewer A): her own decision is visible; Bob's decision is still blinded because
    // the conflict was unblinded to Carol, not to her.
    let (status, body) = fixture
        .running
        .invoke(
            "research.screen_decisions",
            TOKEN,
            json!({"protocol_version_id": version.id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "screen_decisions as alice: {body}");
    let decisions = output(&body)["decisions"]
        .as_array()
        .expect("decisions array");
    let own = decisions
        .iter()
        .find(|row| row["reviewer_position_id"] == json!(seat_a))
        .expect("alice's decision row");
    assert_eq!(own["blinded"], json!(false), "own decision visible: {own}");
    assert_eq!(own["decision"], json!("include"), "{own}");
    let other = decisions
        .iter()
        .find(|row| row["reviewer_position_id"] == json!(seat_b))
        .expect("bob's decision row");
    assert_eq!(
        other["blinded"],
        json!(true),
        "another member's unblinded conflict stays blinded: {other}"
    );
    assert!(
        other.get("decision").is_none(),
        "no decision leaks: {other}"
    );

    // Carol holds the unblinding seat: both decisions are visible to her.
    let (status, body) = fixture
        .running
        .invoke(
            "research.screen_decisions",
            "dev:carol",
            json!({"protocol_version_id": version.id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "screen_decisions as carol: {body}");
    let decisions = output(&body)["decisions"]
        .as_array()
        .expect("decisions array");
    assert!(
        decisions.iter().all(|row| row["blinded"] == json!(false)),
        "the unblinding seat holder sees both decisions: {decisions:?}"
    );

    // Adjudicate the conflict, then complete the screening: everyone sees every decision.
    let mut tx = begin_scoped(&fixture.pg.runtime, tenant)
        .await
        .expect("scope adjudicate");
    conflict_adjudicate_tx(
        &mut tx,
        tenant,
        &NewScreeningAdjudication {
            conflict_id: conflict.id,
            adjudicator_position_id: seat_adv,
            decision: "exclude".to_owned(),
            reason_code: "not_population".to_owned(),
            rationale: "excluded for a declared reason".to_owned(),
            decided_by_user_id: carol,
        },
    )
    .await
    .expect("carol adjudicates");
    tx.commit().await.expect("commit adjudication");

    let complete_approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status)
         VALUES ($1, 'research.screening.complete', 'gate', 'approved') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed complete approval");
    let mut tx = begin_scoped(&fixture.pg.runtime, tenant)
        .await
        .expect("scope complete");
    apply_screening_complete_tx(&mut tx, tenant, version.id, complete_approval, Some(carol))
        .await
        .expect("complete the screening");
    tx.commit().await.expect("commit completion");

    let (status, body) = fixture
        .running
        .invoke(
            "research.screen_decisions",
            TOKEN,
            json!({"protocol_version_id": version.id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "screen_decisions after completion: {body}");
    let decisions = output(&body)["decisions"]
        .as_array()
        .expect("decisions array");
    assert!(
        decisions.iter().all(|row| row["blinded"] == json!(false)),
        "a completed screening reveals every decision: {decisions:?}"
    );
}

/// R20-AUDIT-8 — the pinned profile's rights defaults frame discovered sources, document
/// source captures and imported records: a profile with `store: false` refuses `search_run`
/// and `source_capture` with 409 `rights_denied` and quarantines imported records.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn profile_rights_defaults_frame_search_capture_and_import() {
    let fixture = Fixture::new("research-r20-audit-profile-rights").await;
    let project = fixture.seed_project("profile-rights").await;
    let version = fixture
        .seed_protocol_version(project, "profile-rights")
        .await;

    let (status, body) = fixture
        .invoke(
            "research.profile_create",
            json!({"key": "r20audit-no-store", "name": "No-store profile"}),
        )
        .await;
    assert_eq!(status, 201, "profile_create: {body}");
    let profile_id = output(&body)["id"].as_str().expect("profile id").to_owned();
    let (status, body) = fixture
        .invoke(
            "research.profile_version",
            json!({
                "profile_id": profile_id,
                "definition": {"rights": {"store": false}}
            }),
        )
        .await;
    assert_eq!(status, 201, "profile_version: {body}");
    let version_id = output(&body)["id"].as_str().expect("version id").to_owned();
    let (status, body) = fixture
        .invoke(
            "research.profile_activate",
            json!({"version_id": version_id}),
        )
        .await;
    assert_eq!(status, 200, "profile_activate: {body}");
    let (status, body) = fixture
        .invoke(
            "research.profile_pin",
            json!({"project_id": project, "version_id": version_id}),
        )
        .await;
    assert_eq!(status, 200, "profile_pin: {body}");

    // Search run: refused before any discovery side effect.
    let (status, body) = fixture
        .invoke(
            "research.search_strategy",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "name": "no-store search",
                "databases": ["openalex"],
                "queries": [{"query": "intervention AND outcome"}]
            }),
        )
        .await;
    assert_eq!(status, 201, "search_strategy: {body}");
    let strategy_id = output(&body)["id"]
        .as_str()
        .expect("strategy id")
        .to_owned();
    let (status, body) = fixture
        .invoke("research.search_run", json!({"strategy_id": strategy_id}))
        .await;
    assert_eq!(status, 409, "search_run under store:false: {body}");
    assert_eq!(body["type"], json!("rights_denied"), "{body}");

    // Document-anchored source capture: refused before the capture side effect.
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, title, content_hash, body)
         VALUES ($1, $2, 'No-store capture document', $3, 'one two three') RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(project)
    .bind("2b".repeat(32))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed document");
    let (status, body) = fixture
        .invoke(
            "research.source_capture",
            json!({"document_id": document_id, "locators": [{"page": 1}]}),
        )
        .await;
    assert_eq!(status, 409, "source_capture under store:false: {body}");
    assert_eq!(body["type"], json!("rights_denied"), "{body}");

    // Import create: records without their own rights take the profile defaults and are
    // quarantined instead of stored.
    let (status, body) = fixture
        .invoke(
            "research.import_create",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "source_system": "pubmed",
                "records": [
                    {"kind": "journal_article", "title": "No-store imported record",
                     "meta": {"doi": "10.1000/no-store"}}
                ]
            }),
        )
        .await;
    assert_eq!(status, 201, "import_create: {body}");
    let out = output(&body);
    assert_eq!(
        out["batch"]["imported_count"],
        json!(0),
        "the profile's store:false quarantines the record: {out}"
    );
    assert_eq!(out["batch"]["quarantined_count"], json!(1), "{out}");
    let batch_id = out["batch"]["id"].as_str().expect("batch id").to_owned();
    let (status, body) = fixture
        .invoke("research.quarantine_list", json!({"batch_id": batch_id}))
        .await;
    assert_eq!(status, 200, "quarantine_list: {body}");
    let quarantined = output(&body)["records"].as_array().expect("quarantine");
    assert_eq!(quarantined.len(), 1);
    assert_eq!(
        quarantined[0]["quarantine_reason"],
        json!("rights_denied"),
        "{quarantined:?}"
    );
}

/// R20-AUDIT-9 — a generated draft refuses a document linked to a research source whose rights
/// snapshot forbids model inference: the refusal happens before any inference call.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn generated_draft_refuses_a_document_with_a_restrictive_source() {
    let fixture = Fixture::new("research-r20-audit-document-rights").await;
    let project = fixture.seed_project("document-rights").await;
    let version = fixture
        .seed_protocol_version(project, "document-rights")
        .await;
    let document_id: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, project_id, title, content_hash, body)
         VALUES ($1, $2, 'Restrictive draft document', $3, 'a body that must not leave the tenant')
         RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(project)
    .bind("3c".repeat(32))
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed document");
    let source_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_source
             (tenant_id, kind, title, content_hash, document_id, rights)
         VALUES ($1, 'report', 'Restrictive source', $2, $3,
                 '{\"store\": true, \"process\": true, \"display\": true, \"model_inference\": false}'::jsonb)
         RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind("3c".repeat(32))
    .bind(document_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed restrictive source");
    let (status, body) = fixture
        .invoke(
            "research.extract_propose",
            json!({
                "project_id": project,
                "protocol_version_id": version,
                "document_id": document_id,
                "schema_key": "fields",
                "generate": true
            }),
        )
        .await;
    assert_eq!(
        status, 409,
        "a document with a restrictive source refuses the generated draft: {body}"
    );
    assert_eq!(body["type"], json!("rights_denied"), "{body}");
    assert!(
        body.to_string().contains(&source_id.to_string()),
        "the refusal names the restrictive source: {body}"
    );
}

/// R20-AUDIT-13 — concurrent `research.source_resolve` calls for the same identifier serialise
/// on the advisory lock: both succeed and exactly one source row is registered.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_source_resolve_registers_one_source() {
    let fixture = Fixture::new("research-r20-audit-resolve-race").await;
    let identifier = "https://example.org/raced-source";
    let (first, second) = tokio::join!(
        fixture.invoke("research.source_resolve", json!({"identifier": identifier})),
        fixture.invoke("research.source_resolve", json!({"identifier": identifier}))
    );
    assert_eq!(first.0, 200, "first resolve: {}", first.1);
    assert_eq!(second.0, 200, "second resolve: {}", second.1);
    let out_a = output(&first.1);
    let out_b = output(&second.1);
    assert_eq!(
        out_a["source"]["id"], out_b["source"]["id"],
        "both callers resolve the same source: {out_a} vs {out_b}"
    );
    let deduped = [out_a["deduped"].as_bool(), out_b["deduped"].as_bool()];
    assert!(
        deduped.contains(&Some(true)) && deduped.contains(&Some(false)),
        "exactly one caller registered the source: {deduped:?}"
    );
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM research_source WHERE tenant_id = $1 AND meta->>'url' = $2",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(identifier)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("count sources");
    assert_eq!(count, 1, "one source row for the raced identifier");
}
