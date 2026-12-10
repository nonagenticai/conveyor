//! SPEC_V2 §8.3 and the tranche-review BPMN: a terminal close is taken on the tranche's exit
//! set (conveyor#1460, CR.5).
//!
//! `tranche_review.bpmn` checks the tranche exit set before the review document is prepared and
//! the decision recorded. The review carries the assessment in `evidence.exit_set`; every
//! declared criterion must be assessed met, or the close is refused. `continue`/`pause`/`stop`
//! report on the tranche rather than terminate it and are not bound.
//!
//! `cargo test -p conveyor-actions --test tranche_review_exit`.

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
    let delegation = support::delegation_ref(&running, "dev:alice").await;
    let document = support::tranche_review_document(&running, "dev:alice", &programme).await;

    // A close with no exit-set assessment is refused.
    let input = review_input(&pg, &seeded, &tranche, &delegation, &document, Value::Null).await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, refused) = running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 422, "{refused}");
    assert!(
        refused.to_string().contains("tranche_exit_set_unmet"),
        "the refusal names the unmet criterion: {refused}"
    );

    // An assessment that names the criterion but marks it unmet is refused too.
    let input = review_input(
        &pg,
        &seeded,
        &tranche,
        &delegation,
        &document,
        json!([{"criterion": "definition set accepted", "met": false, "evidence": "not yet"}]),
    )
    .await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, refused) = running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 422, "{refused}");
    assert!(
        refused.to_string().contains("tranche_exit_set_unmet"),
        "{refused}"
    );

    // Every declared criterion met: the close is recorded.
    let input = review_input(
        &pg,
        &seeded,
        &tranche,
        &delegation,
        &document,
        json!([{"criterion": "definition set accepted", "met": true,
                "evidence": "the definition set is accepted"}]),
    )
    .await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, reviewed) = running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 200, "{reviewed}");
    assert_eq!(output(&reviewed)["state"], "closed");
}

/// LIFE.4 (#2166, #2090 P1.4): the PMP closure reads the schedule and cost baselines after the
/// scope baseline, so a plan that froze only scope cannot close and the refusal names the baseline
/// that is missing.
///
/// @verify=LIFE.4
#[tokio::test(flavor = "multi_thread")]
async fn a_pmp_closure_reads_every_baseline() {
    let (pg, running, seeded) = fixture().await;
    let (project, _) =
        support::close::closable_project_with_delegation(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    let reviewer = support::reviewer_id(&pg).await;

    // Scope alone is not the plan: with no schedule baseline the close names schedule.
    sqlx::query(
        "DELETE FROM project_baseline
          WHERE tenant_id = $1 AND project_id = $2 AND kind IN ('schedule', 'cost')",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .execute(&pg.super_pool)
    .await
    .expect("remove the schedule and cost baselines");
    let (status, refused) = support::close::close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{refused}");
    assert!(
        refused
            .to_string()
            .contains("closure_schedule_baseline_missing"),
        "the closure reads the schedule baseline, not only scope: {refused}"
    );

    // A schedule baseline back: the cost baseline is still read and its absence named.
    sqlx::query(
        "INSERT INTO project_baseline
             (tenant_id, project_id, kind, snapshot, taken_by, approved_by)
         VALUES ($1, $2, 'schedule', '{}'::jsonb, $3, $4)",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(seeded.user_id)
    .bind(reviewer)
    .execute(&pg.super_pool)
    .await
    .expect("insert an approved schedule baseline");
    let (status, refused) = support::close::close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{refused}");
    assert!(
        refused
            .to_string()
            .contains("closure_cost_baseline_missing"),
        "the closure reads the cost baseline too: {refused}"
    );

    // Every baseline present: the closure proceeds and the project closes.
    sqlx::query(
        "INSERT INTO project_baseline
             (tenant_id, project_id, kind, snapshot, taken_by, approved_by)
         VALUES ($1, $2, 'cost', '{}'::jsonb, $3, $4)",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(seeded.user_id)
    .bind(reviewer)
    .execute(&pg.super_pool)
    .await
    .expect("insert an approved cost baseline");
    let (status, closed) = support::close::close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{closed}");
    assert_eq!(
        support::close::project_status(&running, &project).await,
        "closed",
        "the complete plan closes"
    );
}
