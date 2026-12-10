//! SPEC_V2 §8.3 and the tranche-review BPMN: a review carries **four** evidence classes —
//! baselines, benefit status, the risk register and blueprint alignment (conveyor#1460, CR.4).
//!
//! The process artefact names the fourth class ("assemble baselines, benefit status, risks and
//! blueprint alignment"); the store resolves every cited id, so a review without it is refused
//! rather than silently accepted as a three-class record. Blueprint alignment cites the
//! programme's live delivery contracts (`programme-manager` SKILL: a missing contract is a
//! finding, never prose).
//!
//! `cargo test -p conveyor-actions --test tranche_review_evidence`.

mod support;

use serde_json::{Value, json};
use uuid::Uuid;

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn id_of(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn create_programme(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            "dev:alice",
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    id_of(output(&body), "id")
}

async fn create_tranche(running: &support::Running, programme: &str, number: i32) -> String {
    let (status, body) = running
        .invoke(
            "tranches.create",
            "dev:alice",
            json!({"programme_id": programme, "number": number}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    id_of(output(&body), "id")
}

#[tokio::test(flavor = "multi_thread")]
async fn a_review_without_blueprint_alignment_is_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Evidence programme").await;
    let tranche = create_tranche(&running, &programme, 0).await;
    // A `continue` authorises the next tranche, so the plan needs one to authorise.
    let _next = create_tranche(&running, &programme, 1).await;
    let delegation = support::delegation_ref(&running, "dev:alice").await;
    let document = support::tranche_review_document(&running, "dev:alice", &programme).await;

    let mut evidence = support::tranche_review_evidence(
        &pg,
        &seeded,
        Uuid::parse_str(&tranche).expect("the tranche id"),
    )
    .await;
    evidence["snapshot_sha"] = json!("0123456789abcdef0123456789abcdef01234567");
    let blueprint = evidence["blueprint_alignment"].clone();
    // The three-class review the defect allowed: drop the fourth class.
    evidence
        .as_object_mut()
        .expect("an evidence object")
        .remove("blueprint_alignment");

    let input = json!({
        "id": tranche,
        "decision": "continue",
        "delegation_ref": delegation,
        "document_id": document,
        "evidence": evidence,
    });
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, refused) = running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "tranche_evidence_missing",
        "the refusal names the missing evidence class: {refused}"
    );

    // A review that carries all four classes is accepted.
    let mut full = evidence_with_blueprint(&pg, &seeded, &tranche, blueprint).await;
    full["snapshot_sha"] = json!("0123456789abcdef0123456789abcdef01234567");
    let input = json!({
        "id": tranche,
        "decision": "continue",
        "delegation_ref": delegation,
        "document_id": document,
        "evidence": full,
    });
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, reviewed) = running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 200, "{reviewed}");
    assert_eq!(output(&reviewed)["state"], "closed");
}

/// A full four-class evidence object for the tranche's programme.
async fn evidence_with_blueprint(
    pg: &support::Pg,
    seeded: &support::Seeded,
    tranche: &str,
    blueprint: Value,
) -> Value {
    let mut evidence = support::tranche_review_evidence(
        pg,
        seeded,
        Uuid::parse_str(tranche).expect("the tranche id"),
    )
    .await;
    evidence["blueprint_alignment"] = blueprint;
    evidence
}
