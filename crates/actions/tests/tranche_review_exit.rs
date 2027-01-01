//! SPEC_V2 §8.3 and the tranche-review BPMN: a terminal close is taken on the tranche's exit
//! set (conveyor#1460, CR.5).
//!
//! `tranche_review.bpmn` checks the tranche exit set before the review document is prepared and
//! the decision recorded. The review carries the assessment in `evidence.exit_set`; every
//! declared criterion must be assessed met, or the close is refused. `continue`/`pause`/`stop`
//! report on the tranche rather than terminate it and are not bound.
//!
//! `cargo test -p conveyor-actions --test tranche_review_exit`.

use crate::support;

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

/// The last tranche, carrying one declared exit criterion.
async fn create_last_tranche(running: &support::Running, programme: &str) -> String {
    let (status, _headers, body) = running
        .invoke_full(
            "tranches.create",
            "dev:alice",
            json!({"programme_id": programme, "number": 0}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = id_of(output(&body), "id");
    let etag = _headers
        .get("etag")
        .cloned()
        .expect("the tranche carries an ETag");
    let (status, body) = running
        .invoke(
            "tranches.update",
            "dev:alice",
            json!({"id": id, "exit_criteria": ["definition set accepted"]}),
            Some(etag.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    id
}

async fn review_input(
    pg: &support::Pg,
    seeded: &support::Seeded,
    tranche: &str,
    delegation: &str,
    document: &str,
    exit_set: Value,
) -> Value {
    let mut evidence = support::tranche_review_evidence(
        pg,
        seeded,
        Uuid::parse_str(tranche).expect("the tranche id"),
    )
    .await;
    // v1-tr2-2: the review names the snapshot it judged.
    evidence["snapshot_sha"] = json!("0123456789abcdef0123456789abcdef01234567");
    if !exit_set.is_null() {
        evidence["exit_set"] = exit_set;
    }
    json!({
        "id": tranche,
        "decision": "close",
        "delegation_ref": delegation,
        "document_id": document,
        "evidence": evidence,
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unmet_exit_set_blocks_the_review() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Exit programme").await;
    let tranche = create_last_tranche(&running, &programme).await;
    let tranche_uuid = Uuid::parse_str(&tranche).expect("the tranche id");
    let delegation = support::delegation_ref(&running, "dev:alice").await;
    let document = support::tranche_review_document(&running, "dev:alice", &programme).await;
    let before_row: (String, Option<Uuid>) = sqlx::query_as(
        "SELECT state, authorisation_review_id FROM programme_tranche
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(tranche_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the tranche row");
    let before_reviews: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM programme_tranche_review
          WHERE tenant_id = $1 AND tranche_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(tranche_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the review rows");

    let cases = [
        ("no exit set", Value::Null),
        (
            "unmet exit set",
            json!([{"criterion": "definition set accepted", "met": false, "evidence": "not yet"}]),
        ),
        (
            "all met",
            json!([{"criterion": "definition set accepted", "met": true,
                    "evidence": "the definition set is accepted"}]),
        ),
    ];
    for (label, exit_set) in cases {
        let input = review_input(&pg, &seeded, &tranche, &delegation, &document, exit_set).await;
        let gate = support::review_gate(&running, "dev:alice", &input).await;
        let (status, refused) = running
            .invoke_approved("tranches.review", "dev:alice", input, None, gate)
            .await;
        assert_eq!(status, 409, "{label}: {refused}");
        assert_eq!(
            refused["type"], "tranche_exit_gate_unavailable",
            "{label}: {refused}"
        );
        let text = refused.to_string();
        assert!(text.contains("#4677/#4597"), "{label}: {text}");
        assert!(text.contains("not built yet"), "{label}: {text}");
        let row: (String, Option<Uuid>) = sqlx::query_as(
            "SELECT state, authorisation_review_id FROM programme_tranche
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(tranche_uuid)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the tranche row");
        assert_eq!(row, before_row, "{label}: tranche changed");
        let reviews: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM programme_tranche_review
              WHERE tenant_id = $1 AND tranche_id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(tranche_uuid)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count review rows");
        assert_eq!(reviews, before_reviews, "{label}: review row written");
    }
}

/// @verify=LIFE.4 — PMP §8.4: the closure reads and names every baseline, not only the scope
/// baseline. A project holding a scope baseline but not a schedule baseline is refused on the
/// schedule; once the schedule is approved it is refused on the cost; with all three it closes.
#[tokio::test(flavor = "multi_thread")]
async fn a_pmp_closure_reads_every_baseline() {
    let (pg, running, seeded) = fixture().await;
    let project = support::close::closable_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");

    // Only the scope baseline survives: the close names the schedule baseline it needs.
    for kind in ["schedule", "cost"] {
        sqlx::query(
            "DELETE FROM project_baseline
              WHERE tenant_id = $1 AND project_id = $2 AND kind = $3",
        )
        .bind(seeded.tenant_id)
        .bind(project_id)
        .bind(kind)
        .execute(&pg.super_pool)
        .await
        .expect("remove the baseline");
    }
    let (status, refused) = support::close::close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "closure_schedule_baseline_missing",
        "the scope baseline alone is not the plan: {refused}"
    );

    // The schedule baseline approved: the close now names the cost baseline.
    support::close::baseline_kind(&running, &project, "schedule", false).await;
    let (status, refused) = support::close::close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "closure_cost_baseline_missing",
        "the close reads the cost baseline too: {refused}"
    );

    // Every baseline approved: the closure reads all three and closes.
    support::close::baseline_kind(&running, &project, "cost", false).await;
    let (status, body) = support::close::close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
}

/// @verify=UNLOCK.2 — #4677/#4597 split: continue and close are refused unconditionally
/// until the engine exit gate exists; no review is recorded and no tranche moves.
#[tokio::test(flavor = "multi_thread")]
async fn close_and_continue_reviews_are_refused_until_the_engine_exit_gate_exists() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Refused closing programme").await;
    let tranche = create_last_tranche(&running, &programme).await;
    let delegation = support::delegation_ref(&running, "dev:alice").await;
    let document = support::tranche_review_document(&running, "dev:alice", &programme).await;

    for decision in ["close", "continue"] {
        let mut input = review_input(
            &pg,
            &seeded,
            &tranche,
            &delegation,
            &document,
            json!([{"criterion": "definition set accepted", "met": true,
                    "evidence": "the definition set is accepted"}]),
        )
        .await;
        input["decision"] = json!(decision);
        let gate = support::review_gate(&running, "dev:alice", &input).await;
        let (status, refused) = running
            .invoke_approved("tranches.review", "dev:alice", input, None, gate)
            .await;
        assert_eq!(status, 409, "{decision}: {refused}");
        assert_eq!(
            refused["type"], "tranche_exit_gate_unavailable",
            "{decision}: {refused}"
        );
        let text = refused.to_string();
        assert!(text.contains("#4677/#4597"), "{decision}: {text}");
        assert!(text.contains("not built yet"), "{decision}: {text}");
        assert!(
            text.contains("closing/continuing is refused"),
            "{decision}: {text}"
        );
    }
    let state: (String, Option<Uuid>) = sqlx::query_as(
        "SELECT state, authorisation_review_id FROM programme_tranche WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&tranche).expect("tranche uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the tranche state");
    assert_eq!(state, ("planned".to_owned(), None));
}

/// @verify=UNLOCK.3 — no caller-supplied `tranche_exit` combination (missing, malformed,
/// fabricated green members, mismatched snapshot, or empty evidence) gets past the refusal;
/// there is no green path through the engine until the follow-up exit gate exists.
#[tokio::test(flavor = "multi_thread")]
async fn no_caller_supplied_exit_evidence_gets_past_the_refusal() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Evidence cannot pass programme").await;
    let tranche = create_last_tranche(&running, &programme).await;
    let delegation = support::delegation_ref(&running, "dev:alice").await;
    let document = support::tranche_review_document(&running, "dev:alice", &programme).await;
    let sha = "0123456789abcdef0123456789abcdef01234567";

    let mut fabricated_members = serde_json::Map::new();
    fabricated_members.insert(
        "M-anything".to_owned(),
        json!({
            "verdict": "green",
            "checks": [{"id": "member-project", "result": "pass"}],
            "snapshot": {"git_sha": sha},
        }),
    );
    let variants: Vec<(&str, Value)> = vec![
        (
            "missing tranche_exit",
            json!({
                "id": tranche, "decision": "close", "delegation_ref": delegation,
                "document_id": document,
                "evidence": support::tranche_review_evidence(&pg, &seeded, Uuid::parse_str(&tranche).expect("tranche uuid")).await,
            }),
        ),
        (
            "empty evidence",
            json!({
                "id": tranche, "decision": "close", "delegation_ref": delegation,
                "document_id": document, "evidence": {},
            }),
        ),
        (
            "fabricated green members",
            json!({
                "id": tranche, "decision": "close", "delegation_ref": delegation,
                "document_id": document,
                "evidence": {
                    "baselines": [], "benefit_status": [], "risk_register": [],
                    "blueprint_alignment": [], "snapshot_sha": sha,
                    "tranche_exit": {
                        "snapshot_sha": sha, "main_sha": sha, "floor_sha": sha,
                        "members": Value::Object(fabricated_members.clone()),
                    },
                },
            }),
        ),
        (
            "fabricated continue evidence",
            json!({
                "id": tranche, "decision": "continue", "delegation_ref": delegation,
                "document_id": document,
                "evidence": {
                    "snapshot_sha": sha,
                    "tranche_exit": {
                        "snapshot_sha": sha, "main_sha": sha, "floor_sha": sha,
                        "members": Value::Object(fabricated_members.clone()),
                    },
                },
            }),
        ),
    ];
    for (name, input) in variants {
        let gate = support::review_gate(&running, "dev:alice", &input).await;
        let (status, refused) = running
            .invoke_approved("tranches.review", "dev:alice", input, None, gate)
            .await;
        assert_eq!(status, 409, "{name}: {refused}");
        assert_eq!(
            refused["type"], "tranche_exit_gate_unavailable",
            "{name}: {refused}"
        );
        assert!(
            refused.to_string().contains("#4677/#4597"),
            "{name}: {refused}"
        );
    }
}
