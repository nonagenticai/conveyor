//! SPEC_V2 §8.3 and the programme-manager procedure: a tranche review carries its published
//! review document (conveyor#1460, CR.2).
//!
//! "A review row without a `document_id`/URL is incomplete" (programme-manager SKILL §4). The
//! input now requires the id, the handler requires an active, published `tranche-review`
//! output, and a document scoped to a project must belong to the reviewed tranche's programme.
//!
//! `cargo test -p conveyor-actions --test tranche_review_docs`.

#[path = "support/mod.rs"]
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

/// A review input for the tranche, with the four evidence classes and the snapshot pin.
async fn base_input(
    pg: &support::Pg,
    seeded: &support::Seeded,
    tranche: &str,
    delegation: &str,
    document: &str,
) -> Value {
    let mut evidence = support::tranche_review_evidence(
        pg,
        seeded,
        Uuid::parse_str(tranche).expect("the tranche id"),
    )
    .await;
    evidence["snapshot_sha"] = json!("0123456789abcdef0123456789abcdef01234567");
    json!({
        "id": tranche,
        "decision": "continue",
        "delegation_ref": delegation,
        "document_id": document,
        "evidence": evidence,
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn a_review_without_its_document_is_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Document programme").await;
    let tranche = create_tranche(&running, &programme, 0).await;
    let _next = create_tranche(&running, &programme, 1).await;
    let delegation = support::delegation_ref(&running, "dev:alice").await;
    let document = support::tranche_review_document(&running, "dev:alice", &programme).await;

    // 1. The input requires the document id.
    let input = base_input(&pg, &seeded, &tranche, &delegation, &document).await;
    let mut missing = input.clone();
    missing
        .as_object_mut()
        .expect("the review input object")
        .remove("document_id");
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, refused) = running
        .invoke_approved("tranches.review", "dev:alice", missing, None, gate)
        .await;
    assert_eq!(status, 422, "{refused}");
    assert!(
        refused.to_string().contains("document_id"),
        "the refusal names the missing document id: {refused}"
    );

    // 2. An unpublished document is refused by the handler.
    let (status, composed) = running
        .invoke(
            "documents.compose",
            "dev:alice",
            json!({
                "title": "Unpublished tranche review",
                "body": conveyor_domain::output_standard::template("tranche-review")
                    .map(|template| template.skeleton)
                    .unwrap_or_else(|| "# Tranche review\n".to_owned()),
                "category": "tranche-review",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{composed}");
    let unpublished = id_of(output(&composed), "id");
    let input = base_input(&pg, &seeded, &tranche, &delegation, &unpublished).await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, refused) = running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 422, "{refused}");
    assert!(
        refused
            .to_string()
            .contains("tranche_review_document_not_published"),
        "an unpublished document cannot be the review's record: {refused}"
    );

    // 3. The published `tranche-review` output is accepted.
    let input = base_input(&pg, &seeded, &tranche, &delegation, &document).await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, reviewed) = running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 200, "{reviewed}");
    assert_eq!(output(&reviewed)["state"], "closed");
}
