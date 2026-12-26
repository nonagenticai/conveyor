//! R14-C (#3423) — the legal terminology-mapping read actions inside the gate:
//! `research.mapping_get` and `research.mapping_for_term`.
//!
//! @verify=R14.3 a proposed mapping is read back by mapping id, by mapping claim id and by
//! either term side with its claim state; accepting it through the human-only
//! `research.claim.accept` gate flips the returned claim state to `accepted` while the
//! legal-governance seat stays vacant; a denylisted regulatory identifier in the input is a
//! typed 422.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const ALICE: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

struct Fixture {
    /// Keeps the per-test database alive for the fixture's lifetime (its guard drops at fixture
    /// drop); no test reads the pools directly.
    #[allow(dead_code)]
    pg: support::Pg,
    seeded: support::Seeded,
    project_id: Uuid,
    protocol_version_id: Uuid,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let programme: Uuid = sqlx::query_scalar(
            "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Research programme') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("seed programme");
        let project_id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, programme_id)
             VALUES ($1, 'research-mapping', 'Research project', $2) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(programme)
        .fetch_one(&pg.super_pool)
        .await
        .expect("seed project");
        let protocol_id: Uuid = sqlx::query_scalar(
            "INSERT INTO research_protocol (tenant_id, key, title, project_id)
             VALUES ($1, 'legal-mapping', 'Legal mapping', $2) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(project_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("seed protocol");
        let protocol_version_id: Uuid = sqlx::query_scalar(
            "INSERT INTO research_protocol_version (tenant_id, protocol_id, version_no, definition, content_hash)
             VALUES ($1, $2, 1, '{\"question\":{\"text\":\"which terms align\"}}'::jsonb, $3) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(protocol_id)
        .bind("a".repeat(64))
        .fetch_one(&pg.super_pool)
        .await
        .expect("seed protocol version");
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            project_id,
            protocol_version_id,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, ALICE, input, None, None, None)
            .await
    }
}

fn propose_input(fixture: &Fixture, from_code: &str, to_code: &str) -> Value {
    json!({
        "protocol_version_id": fixture.protocol_version_id,
        "statement": format!("{from_code} maps to {to_code}"),
        "from_vocabulary": "icd11",
        "from_code": from_code,
        "to_vocabulary": "snomed",
        "to_code": to_code,
        "relation": "exact",
        "method": "expert_panel",
        "confidence": 0.9,
        "assertion_basis": "expert_assertion",
        "basis_text": "expert panel consensus",
    })
}

/// R14.3 — mapping reads by id, claim id and term side, and acceptance through the human-only
/// claim gate while the legal-governance seat is vacant.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mapping_reads_reflect_state_and_accept_through_the_human_gate() {
    let fixture = Fixture::new().await;

    let (status, proposed) = fixture
        .invoke(
            "research.mapping_propose",
            propose_input(&fixture, "1A", "X1"),
        )
        .await;
    assert_eq!(status, 201, "mapping_propose: {proposed}");
    let proposed_out = output(&proposed);
    let mapping_id = proposed_out["mapping"]["id"]
        .as_str()
        .expect("mapping id")
        .to_owned();
    let claim_id = proposed_out["claim"]["id"]
        .as_str()
        .expect("claim id")
        .to_owned();
    assert_eq!(proposed_out["mapping"]["claim_state"], json!("proposed"));

    let (status, second) = fixture
        .invoke(
            "research.mapping_propose",
            propose_input(&fixture, "1A", "X2"),
        )
        .await;
    assert_eq!(status, 201, "second mapping_propose: {second}");

    // Read by mapping id and by mapping claim id.
    let (status, got) = fixture
        .invoke("research.mapping_get", json!({"mapping_id": mapping_id}))
        .await;
    assert_eq!(status, 200, "mapping_get by id: {got}");
    assert_eq!(output(&got)["from_code"], json!("1A"));
    assert_eq!(output(&got)["claim_state"], json!("proposed"));

    let (status, got) = fixture
        .invoke("research.mapping_get", json!({"claim_id": claim_id}))
        .await;
    assert_eq!(status, 200, "mapping_get by claim id: {got}");
    assert_eq!(output(&got)["id"], json!(mapping_id));

    let (status, refused) = fixture
        .invoke(
            "research.mapping_get",
            json!({"mapping_id": mapping_id, "claim_id": claim_id}),
        )
        .await;
    assert_eq!(status, 422, "both ids refused: {refused}");

    // Read by term side: both mappings share the from term; the to term narrows to one.
    let (status, by_from) = fixture
        .invoke(
            "research.mapping_for_term",
            json!({
                "project_id": fixture.project_id,
                "from_vocabulary": "icd11",
                "from_code": "1A",
            }),
        )
        .await;
    assert_eq!(status, 200, "mapping_for_term from side: {by_from}");
    assert_eq!(
        output(&by_from)["mappings"].as_array().map(Vec::len),
        Some(2)
    );

    let (status, by_to) = fixture
        .invoke(
            "research.mapping_for_term",
            json!({
                "project_id": fixture.project_id,
                "to_vocabulary": "snomed",
                "to_code": "X2",
            }),
        )
        .await;
    assert_eq!(status, 200, "mapping_for_term to side: {by_to}");
    let rows = output(&by_to)["mappings"].as_array().expect("mappings");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["to_code"], json!("X2"));

    let (status, refused) = fixture
        .invoke(
            "research.mapping_for_term",
            json!({
                "project_id": fixture.project_id,
                "from_vocabulary": "icd11",
                "from_code": "1A",
                "to_vocabulary": "snomed",
                "to_code": "X2",
            }),
        )
        .await;
    assert_eq!(status, 422, "both term sides refused: {refused}");

    // Accept through the human-only claim gate; the seat stays vacant and the state flips.
    let (status, gate) = fixture
        .invoke("research.mapping_accept", json!({"mapping_id": mapping_id}))
        .await;
    assert_eq!(status, 200, "mapping_accept: {gate}");
    let approval_id = output(&gate)["gate"]["approval_id"]
        .as_str()
        .or_else(|| output(&gate)["approval_id"].as_str())
        .expect("the accept gate opened")
        .to_owned();
    let (status, decided) = fixture
        .running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.decide: {decided}");

    let (status, accepted) = fixture
        .invoke(
            "research.mapping_for_term",
            json!({
                "project_id": fixture.project_id,
                "to_vocabulary": "snomed",
                "to_code": "X1",
                "claim_state": "accepted",
            }),
        )
        .await;
    assert_eq!(status, 200, "accepted mapping_for_term: {accepted}");
    let rows = output(&accepted)["mappings"].as_array().expect("mappings");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"], json!(mapping_id));
    let reviewer_id = support::reviewer_id(&fixture.pg).await;
    assert_eq!(rows[0]["reviewer_user_id"], json!(reviewer_id));
    assert_ne!(
        rows[0]["reviewer_user_id"],
        json!(fixture.seeded.user_id),
        "the reviewer, not the proposer, is recorded"
    );
    assert!(rows[0]["reviewed_at"].is_string());

    // A denylisted regulatory identifier in the input is refused before any write.
    let mut denied = propose_input(&fixture, "1B", "X9");
    denied["statement"] = json!("maps to research_regulatory_provision");
    let (status, refused) = fixture.invoke("research.mapping_propose", denied).await;
    assert_eq!(status, 422, "denylisted identifier: {refused}");
    assert_eq!(refused["type"], json!("regulatory_model_denied"));
}

async fn accept_mapping(fixture: &Fixture, mapping_id: &str) {
    let (status, gate) = fixture
        .invoke("research.mapping_accept", json!({"mapping_id": mapping_id}))
        .await;
    assert_eq!(status, 200, "mapping_accept: {gate}");
    let approval_id = output(&gate)["gate"]["approval_id"]
        .as_str()
        .or_else(|| output(&gate)["approval_id"].as_str())
        .expect("the accept gate opened")
        .to_owned();
    let (status, decided) = fixture
        .running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.decide: {decided}");
}

/// R20.9 — a pinned mapping round-trips its `ConceptRef(system, release, code)` sides, refuses
/// a half pin, and `research.mapping_diff` reports added, changed and unchanged mappings across
/// two releases of one system.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mapping_release_pin_round_trips_and_diffs_releases() {
    let fixture = Fixture::new().await;

    let pinned = |from_code: &str, to_code: &str, from_release: &str, relation: &str| {
        let mut input = propose_input(&fixture, from_code, to_code);
        input["from_system"] = json!("icd11");
        input["from_release"] = json!(from_release);
        input["to_system"] = json!("snomed");
        input["to_release"] = json!("2024");
        input["relation"] = json!(relation);
        input
    };

    let (status, first) = fixture
        .invoke(
            "research.mapping_propose",
            pinned("1A", "X1", "2024", "exact"),
        )
        .await;
    assert_eq!(status, 201, "pinned mapping 2024: {first}");
    let first_id = output(&first)["mapping"]["id"]
        .as_str()
        .expect("mapping id")
        .to_owned();
    assert_eq!(output(&first)["mapping"]["from_system"], json!("icd11"));
    assert_eq!(output(&first)["mapping"]["from_release"], json!("2024"));
    assert_eq!(output(&first)["mapping"]["to_system"], json!("snomed"));
    assert_eq!(output(&first)["mapping"]["to_release"], json!("2024"));

    let (status, second) = fixture
        .invoke(
            "research.mapping_propose",
            pinned("1A", "X1", "2025", "broader"),
        )
        .await;
    assert_eq!(status, 201, "pinned mapping 2025: {second}");
    let second_id = output(&second)["mapping"]["id"]
        .as_str()
        .expect("mapping id")
        .to_owned();

    let (status, third) = fixture
        .invoke(
            "research.mapping_propose",
            pinned("1C", "X3", "2025", "exact"),
        )
        .await;
    assert_eq!(status, 201, "added mapping 2025: {third}");
    let third_id = output(&third)["mapping"]["id"]
        .as_str()
        .expect("mapping id")
        .to_owned();

    // A half pin is refused before any write.
    let mut half = pinned("1D", "X4", "2025", "exact");
    half["from_release"] = Value::Null;
    let (status, refused) = fixture.invoke("research.mapping_propose", half).await;
    assert_eq!(status, 422, "half pin refused: {refused}");

    accept_mapping(&fixture, &first_id).await;
    accept_mapping(&fixture, &second_id).await;
    accept_mapping(&fixture, &third_id).await;

    let (status, got) = fixture
        .invoke("research.mapping_get", json!({"mapping_id": first_id}))
        .await;
    assert_eq!(status, 200, "mapping_get: {got}");
    assert_eq!(output(&got)["from_release"], json!("2024"));
    assert_eq!(output(&got)["claim_state"], json!("accepted"));

    let (status, diff) = fixture
        .invoke(
            "research.mapping_diff",
            json!({
                "project_id": fixture.project_id,
                "system": "icd11",
                "release_a": "2024",
                "release_b": "2025",
            }),
        )
        .await;
    assert_eq!(status, 200, "mapping_diff: {diff}");
    let out = output(&diff);
    assert_eq!(out["removed"].as_array().map(Vec::len), Some(0));
    let added = out["added"].as_array().expect("added");
    assert_eq!(added.len(), 1);
    assert_eq!(added[0]["from_code"], json!("1C"));
    assert_eq!(added[0]["from_release"], json!("2025"));
    let changed = out["changed"].as_array().expect("changed");
    assert_eq!(changed.len(), 1);
    assert_eq!(changed[0]["before"]["relation"], json!("exact"));
    assert_eq!(changed[0]["after"]["relation"], json!("broader"));
    assert_eq!(out["unchanged"], json!(0));

    let (status, refused) = fixture
        .invoke(
            "research.mapping_diff",
            json!({
                "project_id": fixture.project_id,
                "system": " ",
                "release_a": "2024",
                "release_b": "2025",
            }),
        )
        .await;
    assert_eq!(status, 422, "an empty system is refused: {refused}");
}
