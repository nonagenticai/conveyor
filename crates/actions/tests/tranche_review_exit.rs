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

/// @verify=UNLOCK.2
#[tokio::test(flavor = "multi_thread")]
async fn closure_turn_is_the_lowest_unclosed_tranche_and_owner_decided() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, "dev:alice").await;

    // Programme A: tranches 1-13 unclosed. A review of the higher tranche 13 is refused
    // naming the lowest unclosed tranche (1).
    let programme_a = create_programme(&running, "Turn programme").await;
    let programme_a_id = Uuid::parse_str(&programme_a).expect("programme uuid");
    let mut tranches = Vec::new();
    for number in 1..=13 {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
             VALUES ($1, $2, $3, 'planned') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(programme_a_id)
        .bind(number)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the tranche");
        tranches.push(id);
    }
    let higher = tranches[12];
    let document = support::tranche_review_document(&running, "dev:alice", &programme_a).await;
    for decision in ["continue", "close"] {
        let mut evidence = support::tranche_review_evidence(&pg, &seeded, higher).await;
        evidence["snapshot_sha"] = json!("0123456789abcdef0123456789abcdef01234567");
        let input = json!({
            "id": higher,
            "decision": decision,
            "delegation_ref": delegation,
            "document_id": document,
            "evidence": evidence,
        });
        let gate = support::review_gate(&running, "dev:alice", &input).await;
        let (status, refused) = running
            .invoke_approved("tranches.review", "dev:alice", input, None, gate)
            .await;
        assert_eq!(status, 409, "{decision} out of turn: {refused}");
        let text = refused.to_string();
        assert!(text.contains("tranche_not_closure_turn"), "{text}");
        assert!(text.contains("tranche 1"), "names tranche 1: {text}");
        assert!(text.contains("lowest-numbered unclosed tranche"), "{text}");
    }

    // Programme B: a single tranche 0. A close approved by a rule decision (not a person) is
    // refused; the human-approved close succeeds.
    let programme_b = create_programme(&running, "Owner-decided programme").await;
    let programme_b_id = Uuid::parse_str(&programme_b).expect("programme uuid");
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 0, 'planned') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme_b_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert tranche 0");
    let document_b = support::tranche_review_document(&running, "dev:alice", &programme_b).await;
    let mut evidence = support::tranche_review_evidence(&pg, &seeded, tranche).await;
    evidence["snapshot_sha"] = json!("0123456789abcdef0123456789abcdef01234567");
    let input = json!({
        "id": tranche,
        "decision": "close",
        "delegation_ref": delegation,
        "document_id": document_b,
        "evidence": evidence,
    });
    let target = conveyor_actions::spine::tranche_review_target(tranche);
    let reviewer = support::reviewer_id(&pg).await;
    let approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, 'tranches.review', 'action', 'approved', jsonb_build_object('target', $2::text))
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(&target)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the rule approval");
    sqlx::query(
        "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision, decided_by_kind)
         VALUES ($1, $2, $3, 'approve', 'rule')",
    )
    .bind(seeded.tenant_id)
    .bind(approval)
    .bind(reviewer)
    .execute(&pg.super_pool)
    .await
    .expect("insert the rule decision");
    let (status, refused) = running
        .invoke_approved(
            "tranches.review",
            "dev:alice",
            input.clone(),
            None,
            approval,
        )
        .await;
    assert_eq!(status, 409, "a rule-decided close: {refused}");
    assert!(
        refused
            .to_string()
            .contains("tranche_close_human_decision_required"),
        "{refused}"
    );

    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, body) = running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 200, "the human-decided close records: {body}");
    assert_eq!(output(&body)["state"], "closed", "{body}");
}

/// @verify=UNLOCK.3
#[tokio::test(flavor = "multi_thread")]
async fn exit_gate_is_judged_at_the_accepted_snapshot_sha_in_the_engine() {
    let (pg, running, seeded) = fixture().await;
    let delegation = support::delegation_ref(&running, "dev:alice").await;

    fn git_sha(args: &[&str]) -> Option<String> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        Some(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    }
    let tip = git_sha(&["rev-parse", "HEAD"]).expect("the test checkout has a HEAD commit");
    let older = git_sha(&["rev-parse", "HEAD~1"])
        .filter(|sha| *sha != tip)
        .unwrap_or_else(|| tip.clone());

    async fn make_case(
        running: &support::Running,
        pg: &support::Pg,
        seeded: &support::Seeded,
        name: &str,
    ) -> (String, Uuid, String, String) {
        let programme = create_programme(running, name).await;
        let programme_id = Uuid::parse_str(&programme).expect("programme uuid");
        let tranche: Uuid = sqlx::query_scalar(
            "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
             VALUES ($1, $2, 0, 'planned') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(programme_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert tranche 0");
        let key = format!("M-{}", Uuid::now_v7().simple());
        sqlx::query(
            "INSERT INTO project (tenant_id, key, name, status, programme_id, tranche_id)
             VALUES ($1, $2, 'Exit member', 'active', $3, $4)",
        )
        .bind(seeded.tenant_id)
        .bind(&key)
        .bind(programme_id)
        .bind(tranche)
        .execute(&pg.super_pool)
        .await
        .expect("insert the member project");
        let document = support::tranche_review_document(running, "dev:alice", &programme).await;
        (programme, tranche, key, document)
    }

    #[allow(clippy::too_many_arguments)]
    async fn close_input(
        pg: &support::Pg,
        seeded: &support::Seeded,
        tranche: Uuid,
        document: &str,
        delegation: &str,
        key: &str,
        snapshot: &str,
        main_sha: &str,
        floor_sha: &str,
    ) -> Value {
        let mut evidence = support::tranche_review_evidence(pg, seeded, tranche).await;
        evidence["snapshot_sha"] = json!(snapshot);
        let mut members = serde_json::Map::new();
        members.insert(
            key.to_owned(),
            json!({
                "verdict": "green",
                "checks": [{"id": "member-project", "result": "pass"}],
                "snapshot": {"git_sha": snapshot},
            }),
        );
        evidence["tranche_exit"] = json!({
            "snapshot_sha": snapshot,
            "main_sha": main_sha,
            "floor_sha": floor_sha,
            "members": Value::Object(members),
        });
        json!({
            "id": tranche,
            "decision": "close",
            "delegation_ref": delegation,
            "document_id": document,
            "evidence": evidence,
        })
    }

    // An accepted snapshot sha that is an ancestor of main (not the tip) and at or after the
    // round floor, with every member receipt green at that sha: the review is accepted.
    let (_p, tranche, key, document) = make_case(&running, &pg, &seeded, "Accepted snapshot").await;
    let input = close_input(
        &pg,
        &seeded,
        tranche,
        &document,
        &delegation,
        &key,
        &older,
        &tip,
        &older,
    )
    .await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, body) = running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 200, "accepted snapshot sha: {body}");
    assert_eq!(output(&body)["state"], "closed", "{body}");

    // A snapshot sha that is not an ancestor of main is refused.
    let (_p, tranche, key, document) =
        make_case(&running, &pg, &seeded, "Non-ancestor snapshot").await;
    let not_ancestor_main = if older != tip {
        older.clone()
    } else {
        "0".repeat(40)
    };
    let input = close_input(
        &pg,
        &seeded,
        tranche,
        &document,
        &delegation,
        &key,
        &tip,
        &not_ancestor_main,
        &tip,
    )
    .await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, refused) = running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 409, "a non-ancestor sha is refused: {refused}");
    let text = refused.to_string();
    assert!(text.contains("tranche_exit_gate_refused"), "{text}");
    assert!(text.contains("not in main's ancestry"), "{text}");

    // A snapshot sha older than the round floor is refused.
    let (_p, tranche, key, document) =
        make_case(&running, &pg, &seeded, "Pre-floor snapshot").await;
    let floor = if older != tip {
        tip.clone()
    } else {
        "f".repeat(40)
    };
    let input = close_input(
        &pg,
        &seeded,
        tranche,
        &document,
        &delegation,
        &key,
        &older,
        &tip,
        &floor,
    )
    .await;
    let gate = support::review_gate(&running, "dev:alice", &input).await;
    let (status, refused) = running
        .invoke_approved("tranches.review", "dev:alice", input, None, gate)
        .await;
    assert_eq!(status, 409, "a pre-floor sha is refused: {refused}");
    let text = refused.to_string();
    assert!(text.contains("tranche_exit_gate_refused"), "{text}");
    assert!(text.contains("older than the round floor"), "{text}");
}
