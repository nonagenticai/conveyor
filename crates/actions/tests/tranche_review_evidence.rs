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

/// @verify=LIFE.5 — v1-p83-5: `programmes.update` cannot write `closed` around the close gate.
/// With no closure review recorded the refusal names the missing review; once the approved
/// review asset exists it names the missing measurement plan. Both refusals write nothing.
#[tokio::test(flavor = "multi_thread")]
async fn a_programme_close_needs_a_review_and_a_plan() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Close evidence programme").await;
    let programme_id: Uuid = programme.parse().expect("the programme uuid");
    // The closure review is a governed `closure` asset owned by a project of the programme.
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Close evidence', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("CE-{}", Uuid::now_v7().simple()))
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the programme's project");

    // No review: refused, naming the review the programme has not recorded.
    let (status, refused) = support::close::update_programme_closed(&running, &programme).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "programme_closure_asset_missing",
        "the close names the missing closure review: {refused}"
    );

    // The review exists; the measurement plan does not — the refusal names the plan.
    sqlx::query(
        "INSERT INTO governed_asset (tenant_id, kind, key, title, project_id, status)
         VALUES ($1, 'closure', $2, 'Closure', $3, 'approved')",
    )
    .bind(seeded.tenant_id)
    .bind(format!("closure-{}", Uuid::now_v7().simple()))
    .bind(project)
    .execute(&pg.super_pool)
    .await
    .expect("insert the closure review asset");
    let (status, refused) = support::close::update_programme_closed(&running, &programme).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "programme_realization_plan_missing",
        "the close names the missing measurement plan: {refused}"
    );
}

/// @verify=LIFE.6 — #4677: every non-retired tranche is work-authorised automatically, so a
/// missing review link does not refuse the close; a retired tranche is refused closure.
#[tokio::test(flavor = "multi_thread")]
async fn authorisation_and_review_evidence_are_typed() {
    let (pg, running, seeded) = fixture().await;
    let project = support::close::programme_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");

    let (tranche, review): (Uuid, Option<Uuid>) = sqlx::query_as(
        "SELECT t.id, t.authorisation_review_id
           FROM programme_tranche t
           JOIN project p ON p.tenant_id = t.tenant_id AND p.programme_id = t.programme_id
          WHERE p.id = $1 AND t.tenant_id = $2 AND t.number = 1",
    )
    .bind(project_id)
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project's tranche");
    let review = review.expect("the fixture linked its continue review");

    // #4677: a live tranche is work-authorised automatically — unlinking the review changes
    // nothing; the close moves past the tranche gate to the next gate (closure_gate_missing).
    sqlx::query(
        "UPDATE programme_tranche SET authorisation_review_id = NULL
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .execute(&pg.super_pool)
    .await
    .expect("unlink the review");
    let (status, refused) = support::close::close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"], "closure_gate_missing",
        "a live tranche needs no review link: {refused}"
    );

    // Paused, stopped and retired tranches are refused closure.
    for state in ["paused", "stopped", "retired"] {
        sqlx::query("UPDATE programme_tranche SET state = $3 WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(tranche)
            .bind(state)
            .execute(&pg.super_pool)
            .await
            .expect("set tranche state");
        let (status, refused) = support::close::close(&pg, &running, &seeded, &project).await;
        assert_eq!(status, 409, "{state}: {refused}");
        assert_eq!(
            refused["type"], "closure_tranche_not_authorised",
            "a {state} tranche refuses the close: {refused}"
        );
    }
    let _ = review;
}

/// @verify=EXITENG.10 — tranches run side by side, so an open lower-numbered tranche does not hold
/// a project's close back. A retired, paused or stopped tranche of its own still does.
#[tokio::test(flavor = "multi_thread")]
async fn a_project_closes_while_a_lower_numbered_tranche_is_open() {
    let (pg, running, seeded) = fixture().await;
    let project = support::close::closable_project(&pg, &running, &seeded).await;
    let project_id: Uuid = project.parse().expect("the project uuid");
    let lower: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         SELECT tenant_id, programme_id, 0, 'authorised' FROM project
          WHERE tenant_id = $1 AND id = $2
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("open a lower-numbered tranche");
    let own: Uuid = sqlx::query_scalar(
        "SELECT t.id FROM programme_tranche t
           JOIN project p ON p.tenant_id = t.tenant_id AND p.programme_id = t.programme_id
          WHERE p.tenant_id = $1 AND p.id = $2 AND t.number = 1",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project's own tranche");
    let set_state = async |state: &str| {
        sqlx::query("UPDATE programme_tranche SET state = $3 WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(own)
            .bind(state)
            .execute(&pg.super_pool)
            .await
            .expect("set the tranche's state");
    };

    for state in ["retired", "paused", "stopped"] {
        set_state(state).await;
        let (status, refused) = support::close::close(&pg, &running, &seeded, &project).await;
        assert_eq!(status, 409, "{state}: {refused}");
        assert_eq!(
            refused["type"], "closure_tranche_not_authorised",
            "a {state} tranche refuses the close: {refused}"
        );
    }
    set_state("authorised").await;

    let (status, body) = support::close::close(&pg, &running, &seeded, &project).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["project"]["status"], "closed", "{body}");
    for (tranche, which) in [(own, "its own"), (lower, "the lower")] {
        let state: String = sqlx::query_scalar(
            "SELECT state FROM programme_tranche WHERE tenant_id = $1 AND id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(tranche)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the tranche");
        assert_eq!(state, "authorised", "{which} tranche stays open");
    }
}
