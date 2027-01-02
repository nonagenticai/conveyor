//! SPEC_V2 §8.3 and the tranche-review BPMN: a terminal close is taken on the tranche's exit
//! set (conveyor#1460, CR.5).
//!
//! `tranche_review.bpmn` checks the tranche exit set before the review document is prepared and
//! the decision recorded. The review carries the assessment in `evidence.exit_set`; every
//! declared criterion must be assessed met, or the close is refused. `continue`/`pause`/`stop`
//! report on the tranche rather than terminate it and are not bound.
//!
//! `cargo test -p conveyor-actions --test tranche_review_exit`.

use crate::person_decides::{agent_operated_approver, approval_waived, given_through};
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

/// A last tranche whose exit set is met, and the input of the review that closes it.
async fn reviewable_tranche(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    programme: &str,
) -> (String, Value) {
    let programme = create_programme(running, programme).await;
    let tranche = create_last_tranche(running, &programme).await;
    let delegation = support::delegation_ref(running, "dev:alice").await;
    let document = support::tranche_review_document(running, "dev:alice", &programme).await;
    let met = json!([{"criterion": "definition set accepted", "met": true,
                      "evidence": "the definition set is accepted"}]);
    let input = review_input(pg, seeded, &tranche, &delegation, &document, met).await;
    (tranche, input)
}

async fn tranche_state(pg: &support::Pg, tranche: &str) -> String {
    sqlx::query_scalar("SELECT state FROM programme_tranche WHERE id = $1::uuid")
        .bind(tranche)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the tranche")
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

/// conveyor#4616: a tranche review relies on a person's decision. A gate whose stored decision is a
/// rule's, an agent's or a service's records no review; the same gate decided by a person does.
/// Also proves PERSON.3
#[tokio::test(flavor = "multi_thread")]
async fn a_tranche_review_relies_on_a_persons_decision() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Person programme").await;
    let tranche = create_last_tranche(&running, &programme).await;
    let delegation = support::delegation_ref(&running, "dev:alice").await;
    let document = support::tranche_review_document(&running, "dev:alice", &programme).await;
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
    let label = |kind: &'static str| {
        sqlx::query(
            "UPDATE approval_decision
                SET decided_by_kind = $2, via = jsonb_build_object('delegation_ref', $3::text)
              WHERE approval_id = $1",
        )
        .bind(gate)
        .bind(kind)
        .bind(delegation.clone())
        .execute(&pg.super_pool)
    };
    for kind in ["rule", "agent", "service"] {
        let labelled = label(kind).await.expect("label the decision");
        assert!(labelled.rows_affected() > 0, "the gate carries a decision");
        let (status, refused) = running
            .invoke_approved("tranches.review", "dev:alice", input.clone(), None, gate)
            .await;
        assert_eq!(status, 403, "{kind}: {refused}");
        assert_eq!(
            refused["type"], "closure_person_required",
            "{kind}: {refused}"
        );
        let state: String =
            sqlx::query_scalar("SELECT state FROM programme_tranche WHERE id = $1::uuid")
                .bind(&tranche)
                .fetch_one(&pg.super_pool)
                .await
                .expect("read the tranche");
        assert_ne!(state, "closed", "{kind}");
    }
    label("human").await.expect("restore the label");
    let (status, reviewed) = running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 200, "a person's decision: {reviewed}");
    assert_eq!(output(&reviewed)["state"], "closed");
}

/// A tranche review does not rely on a decision that was given through an agent-operated account,
/// also when it is stored as a person's. The same gate decided by a person records the review.
#[tokio::test(flavor = "multi_thread")]
async fn a_tranche_review_does_not_rely_on_an_agent_operated_accounts_decision() {
    let (pg, running, seeded) = fixture().await;
    let (tranche, input) = reviewable_tranche(&pg, &running, &seeded, "Operated programme").await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let person = support::reviewer_id(&pg).await;
    let (operated, _) = agent_operated_approver(&pg, &seeded).await;
    let review =
        || running.invoke_approved("tranches.review", "dev:alice", input.clone(), None, gate);

    given_through(&pg, gate, person, operated).await;
    let (status, refused) = review().await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], "closure_person_required", "{refused}");
    assert_ne!(tranche_state(&pg, &tranche).await, "closed");

    given_through(&pg, gate, operated, person).await;
    let (status, reviewed) = review().await;
    assert_eq!(status, 200, "a person's decision: {reviewed}");
    assert_eq!(output(&reviewed)["state"], "closed");
}

/// A policy row that waives the approval of a tranche review has no effect: the review asks for its
/// approval, and is recorded with a person's.
#[tokio::test(flavor = "multi_thread")]
async fn a_waiver_does_not_replace_the_approval_of_a_tranche_review() {
    let (pg, running, seeded) = fixture().await;
    let (tranche, input) = reviewable_tranche(&pg, &running, &seeded, "Waived programme").await;
    approval_waived(&pg, &seeded, "tranches.review").await;

    let (status, refused) = running
        .invoke(
            "tranches.review",
            "dev:alice",
            input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], "approval_required", "{refused}");
    assert_ne!(tranche_state(&pg, &tranche).await, "closed");

    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, reviewed) = running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 200, "with its approval: {reviewed}");
    assert_eq!(output(&reviewed)["state"], "closed");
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

async fn insert_tranche(
    pg: &support::Pg,
    seeded: &support::Seeded,
    programme: &str,
    number: i32,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, $3, 'planned') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(programme).expect("the programme id"))
    .bind(number)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the tranche")
}

/// The tranches of a programme as (number, state), lowest first.
async fn tranche_states(
    pg: &support::Pg,
    seeded: &support::Seeded,
    programme: &str,
) -> Vec<(i32, String)> {
    sqlx::query_as(
        "SELECT number, state FROM programme_tranche
          WHERE tenant_id = $1 AND programme_id = $2 ORDER BY number",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(programme).expect("the programme id"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the tranches")
}

/// Request the review. A tranche that does not pass the exit gate is refused here.
async fn request(running: &support::Running, input: &Value) -> (u16, Value) {
    running
        .invoke(
            "approvals.request",
            "dev:alice",
            json!({"gate": "tranches.review", "kind": "action", "action": "tranches.review",
                   "input": input}),
            None,
            None,
            None,
        )
        .await
}

/// Record the review under a gate that a person approved for exactly this review; a refused
/// request is the answer.
async fn review(running: &support::Running, input: &Value) -> (u16, Value) {
    let asked = request(running, input).await;
    if asked.0 != 200 {
        return asked;
    }
    let gate = support::review_gate(running, "dev:alice", input).await;
    running
        .invoke_approved("tranches.review", "dev:alice", input.clone(), None, gate)
        .await
}

/// @verify=UNLOCK.2 — a tranche closes as soon as its own work and its prerequisites are finished,
/// whatever its number (owner ruling 2026-12-31), and by default a person decides it. The name is
/// from the time before the engine exit gate existed (#4597).
#[tokio::test(flavor = "multi_thread")]
async fn close_and_continue_reviews_are_refused_until_the_engine_exit_gate_exists() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, "dev:alice").await;

    // Tranches 12 and 13 close while 1 to 11 are still in the plan.
    let programme = create_programme(&running, "Side by side programme").await;
    let document = support::tranche_review_document(&running, "dev:alice", &programme).await;
    let mut tranches = Vec::new();
    for number in 1..=13 {
        tranches.push(insert_tranche(&pg, &seeded, &programme, number).await);
    }
    let (twelfth, last) = (tranches[11].to_string(), tranches[12].to_string());
    let mut states: Vec<(i32, String)> = (1..=13).map(|n| (n, "planned".to_owned())).collect();
    for (tranche, decision, after) in [
        (&twelfth, "continue", ["closed", "authorised"]),
        (&last, "close", ["closed", "closed"]),
    ] {
        let mut input =
            review_input(&pg, &seeded, tranche, &delegation, &document, Value::Null).await;
        input["decision"] = json!(decision);
        let (status, body) = review(&running, &input).await;
        assert_eq!(status, 200, "{decision}: {body}");
        assert_eq!(output(&body)["state"], "closed", "{decision}: {body}");
        states[11].1 = after[0].to_owned();
        states[12].1 = after[1].to_owned();
        assert_eq!(tranche_states(&pg, &seeded, &programme).await, states);
    }

    // A rule's decision does not close a tranche; a person's does.
    let programme = create_programme(&running, "Person decides programme").await;
    let document = support::tranche_review_document(&running, "dev:alice", &programme).await;
    let only = insert_tranche(&pg, &seeded, &programme, 0).await;
    let input = review_input(
        &pg,
        &seeded,
        &only.to_string(),
        &delegation,
        &document,
        Value::Null,
    )
    .await;
    let (status, asked) = request(&running, &input).await;
    assert_eq!(status, 200, "{asked}");
    let by_rule: Uuid = serde_json::from_value(output(&asked)["id"].clone()).expect("an id");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(by_rule)
        .execute(&pg.super_pool)
        .await
        .expect("approve the request");
    sqlx::query(
        "INSERT INTO approval_decision
             (tenant_id, approval_id, approver_id, decision, decided_by_kind)
         VALUES ($1, $2, $3, 'approve', 'rule')",
    )
    .bind(seeded.tenant_id)
    .bind(by_rule)
    .bind(support::reviewer_id(&pg).await)
    .execute(&pg.super_pool)
    .await
    .expect("insert the rule's decision");
    let (status, refused) = running
        .invoke_approved("tranches.review", "dev:alice", input.clone(), None, by_rule)
        .await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(refused["type"], "closure_person_required", "{refused}");
    assert_eq!(
        tranche_states(&pg, &seeded, &programme).await,
        [(0, "planned".to_owned())]
    );
    let (status, body) = review(&running, &input).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "closed", "{body}");
}

/// @verify=UNLOCK.3 — the facts come from the record: nothing the caller writes about the exit
/// replaces a merge or a closed member that is not on record, and an older merged commit passes
/// although it is not the tip. The name is from the time before the engine exit gate existed.
#[tokio::test(flavor = "multi_thread")]
async fn no_caller_supplied_exit_evidence_gets_past_the_refusal() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Evidence cannot pass programme").await;
    let delegation = support::delegation_ref(&running, "dev:alice").await;
    let document = support::tranche_review_document(&running, "dev:alice", &programme).await;
    let first = insert_tranche(&pg, &seeded, &programme, 0).await;
    let last = insert_tranche(&pg, &seeded, &programme, 1).await;
    let programme_id = Uuid::parse_str(&programme).expect("the programme id");
    let closed = support::closed_member(&pg, &seeded, programme_id, first).await;
    let open = support::closed_member(&pg, &seeded, programme_id, last).await;
    let set_status = async |status: &str| {
        sqlx::query("UPDATE project SET status = $3 WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(open)
            .bind(status)
            .execute(&pg.super_pool)
            .await
            .expect("set the member's status");
    };
    let open_key: String =
        sqlx::query_scalar("SELECT key FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(open)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the member");
    let claim = |sha: &str, members: Value| json!({"snapshot_sha": sha, "main_sha": sha, "floor_sha": sha, "members": members});
    let green = |sha: &str| {
        json!({"verdict": "green", "checks": [{"id": "member-project", "result": "pass"}],
               "snapshot": {"git_sha": sha}})
    };
    let refused_naming = |outcome: (u16, Value), named: &str, what: &str| {
        let (status, refused) = outcome;
        assert_eq!(status, 409, "{what}: {refused}");
        assert_eq!(
            refused["type"], "tranche_exit_gate_refused",
            "{what}: {refused}"
        );
        assert!(refused.to_string().contains(named), "{what}: {refused}");
    };

    // An open member: no exit block the caller sends makes it closed.
    set_status("active").await;
    let other_sha = "fedcba9876543210fedcba9876543210fedcba98";
    let mut members = serde_json::Map::new();
    members.insert(open_key.clone(), green(support::SNAPSHOT_SHA));
    for (what, block) in [
        ("no exit block", Value::Null),
        ("an exit block that is not an object", json!("green")),
        ("an empty exit block", json!({})),
        (
            "fabricated green members",
            claim(support::SNAPSHOT_SHA, Value::Object(members.clone())),
        ),
        (
            "an exit block for another commit",
            claim(other_sha, Value::Object(members.clone())),
        ),
    ] {
        let mut input = review_input(
            &pg,
            &seeded,
            &last.to_string(),
            &delegation,
            &document,
            Value::Null,
        )
        .await;
        input["evidence"]["tranche_exit"] = block;
        refused_naming(review(&running, &input).await, &open_key, what);
    }
    // The same for a `continue`.
    let mut input = review_input(
        &pg,
        &seeded,
        &first.to_string(),
        &delegation,
        &document,
        Value::Null,
    )
    .await;
    input["decision"] = json!("continue");
    sqlx::query("UPDATE project SET status = 'active' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(closed)
        .execute(&pg.super_pool)
        .await
        .expect("open the other member");
    input["evidence"]["tranche_exit"] =
        claim(support::SNAPSHOT_SHA, Value::Object(members.clone()));
    refused_naming(
        review(&running, &input).await,
        "the project is active, not closed",
        "a fabricated continue",
    );
    set_status("closed").await;

    // A commit without a merge on record stays unknown, whatever the caller claims.
    let mut input = review_input(
        &pg,
        &seeded,
        &last.to_string(),
        &delegation,
        &document,
        Value::Null,
    )
    .await;
    input["evidence"]["snapshot_sha"] = json!(other_sha);
    input["evidence"]["tranche_exit"] = claim(other_sha, Value::Object(members));
    refused_naming(
        review(&running, &input).await,
        "is on the default branch is unknown",
        "a commit that is not merged",
    );

    // Merged, but before this review round began.
    sqlx::query(
        "UPDATE programme_tranche SET state = 'authorised', authorised_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(last)
    .execute(&pg.super_pool)
    .await
    .expect("authorise the tranche");
    support::merge_commit(
        &pg,
        &seeded,
        open,
        other_sha,
        "main",
        "2020-01-01T00:00:00Z",
    )
    .await;
    refused_naming(
        review(&running, &input).await,
        "before this review round began",
        "a commit from before the round",
    );
    let states = tranche_states(&pg, &seeded, &programme).await;
    assert_eq!(
        states,
        [(0, "planned".to_owned()), (1, "authorised".to_owned())]
    );

    // An older merged commit passes; a later merge is the tip by now.
    input["evidence"]["snapshot_sha"] = json!(support::SNAPSHOT_SHA);
    support::merge_commit(
        &pg,
        &seeded,
        open,
        "6666666666666666666666666666666666666666",
        "main",
        "2100-06-01T00:00:00Z",
    )
    .await;
    let (status, body) = review(&running, &input).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "closed", "{body}");
}
