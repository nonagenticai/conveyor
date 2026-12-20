//! conveyor#2276 — the cadence cycle is executable: `cadences.plan|demo|retro|refine` over the
//! existing programme, cadence and WBS rows, with the designed approval row as the one demo
//! record (ADR 0030 §3–§4; SPEC_V2 §8.3).
//!
//! `cargo test -p conveyor-actions --test cadence_execution`.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn refused(status: u16, body: &Value, field: &str) {
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    let fields: Vec<&str> = body["errors"]
        .as_array()
        .expect("errors[] is populated")
        .iter()
        .filter_map(|error| error["field"].as_str())
        .collect();
    assert!(fields.contains(&field), "{fields:?} in {body}");
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn create_programme(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_project(
    running: &support::Running,
    title: &str,
    programme: Option<&str>,
) -> String {
    let mut input = json!({"title": title, "project_type_code": "delivery"});
    if let Some(programme) = programme {
        input["programme_id"] = json!(programme);
    }
    let (status, body) = running
        .invoke("projects.create", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// Put a programme-bound project into an authorised tranche and activate it, so a run may
/// legitimately start on it (#2604 gates `runs.create` by project-start authority).
async fn authorise_project(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project: &str,
    programme: &str,
) {
    let programme_id = Uuid::parse_str(programme).expect("programme uuid");
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, name, state)
         VALUES ($1, $2, 1, 'Tranche 1', 'authorised') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the authorised tranche");
    let review: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche_review (tenant_id, tranche_id, decision, evidence,
                                               reviewed_by)
         VALUES ($1, $2, 'continue', '{\"acceptance\": \"fixture\"}'::jsonb, $3)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(tranche)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the authorising review");
    sqlx::query(
        "UPDATE programme_tranche SET authorisation_review_id = $2
          WHERE tenant_id = $1 AND id = $3",
    )
    .bind(seeded.tenant_id)
    .bind(review)
    .bind(tranche)
    .execute(&pg.super_pool)
    .await
    .expect("link the review");
    sqlx::query(
        "UPDATE project SET meta = meta || '{\"tranche\": 1}'::jsonb
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(project).expect("project uuid"))
    .execute(&pg.super_pool)
    .await
    .expect("name the project's tranche");
    let (status, activated) = running
        .invoke(
            "projects.activate",
            TOKEN,
            json!({"id": project}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{activated}");
}

async fn create_cadence(
    running: &support::Running,
    programme: &str,
    kind: &str,
    meta: Option<Value>,
) -> String {
    let mut input = json!({"programme_id": programme, "kind": kind, "period": "PI-2027.1"});
    if let Some(meta) = meta {
        input["meta"] = meta;
    }
    let (status, body) = running
        .invoke("cadences.create", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn create_deliverable(
    running: &support::Running,
    project: &str,
    inputs: (i32, i32, i32, i32),
) -> (String, i64) {
    let (status, body) = running
        .invoke(
            "wbs.create",
            TOKEN,
            json!({
                "project_id": project,
                "kind": "deliverable",
                "title": "The increment",
                "business_value": inputs.0,
                "time_criticality": inputs.1,
                "risk_reduction": inputs.2,
                "job_size": inputs.3,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let out = output(&body);
    (text(out, "id"), out["version"].as_i64().expect("a version"))
}

/// A board with an intake and an active lane, and the card type a retro or a PI drafts.
async fn board_with_lanes(pg: &support::Pg, tenant: Uuid, project: &str, code: &str) -> Uuid {
    let project_id = Uuid::parse_str(project).expect("the project id");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Cadence board', 0) RETURNING id",
    )
    .bind(tenant)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the board");
    for (name, position, kind, wip) in [
        ("Intake", 0, "intake", None),
        ("Active", 1, "active", Some(10)),
    ] {
        sqlx::query(
            "INSERT INTO list (tenant_id, board_id, name, position, kind, wip_limit)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(tenant)
        .bind(board)
        .bind(name)
        .bind(position)
        .bind(kind)
        .bind(wip)
        .execute(&pg.super_pool)
        .await
        .expect("insert the lane");
    }
    sqlx::query(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, $2, $2)
         ON CONFLICT DO NOTHING",
    )
    .bind(tenant)
    .bind(code)
    .execute(&pg.super_pool)
    .await
    .expect("insert the card type");
    board
}

/// One open backlog row with the four typed WSJF inputs.
async fn backlog(
    pg: &support::Pg,
    tenant: Uuid,
    project: &str,
    title: &str,
    inputs: (i32, i32, i32, i32),
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, position, kind, title, status,
                               business_value, time_criticality, risk_reduction, job_size)
         VALUES ($1, $2, 0, 'deliverable', $3, 'open', $4, $5, $6, $7) RETURNING id",
    )
    .bind(tenant)
    .bind(Uuid::parse_str(project).expect("the project id"))
    .bind(title)
    .bind(inputs.0)
    .bind(inputs.1)
    .bind(inputs.2)
    .bind(inputs.3)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert a backlog row")
}

/// The approved human PI-plan gate `materialise_pi_tx` requires.
async fn approve_plan(pg: &support::Pg, tenant: conveyor_domain::TenantId, cadence: Uuid) {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope");
    let mut new = conveyor_store::approval::NewApproval::new(
        conveyor_store::spine::PI_PLAN_APPROVAL_GATE,
        "plan",
    );
    new.meta = json!({ "target": cadence.to_string() });
    let approval = conveyor_store::approval::insert_approval_tx(&mut tx, tenant, &new)
        .await
        .expect("insert the plan gate");
    let approver: Uuid =
        sqlx::query_scalar("INSERT INTO app_user (display_name) VALUES ('Approver') RETURNING id")
            .fetch_one(&mut *tx)
            .await
            .expect("insert the approver");
    conveyor_store::approval::record_decision_tx(
        &mut tx,
        tenant,
        approval.id,
        &conveyor_domain::Decision::approve(approver),
        false,
    )
    .await
    .expect("approve the plan");
    tx.commit().await.expect("commit the plan gate");
}

/// @verify=CAD.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pi_plan_selects_items_and_records_the_planning_cadence() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "PI plan").await;
    let project = create_project(&running, "PI plan delivery", Some(&programme)).await;
    let board = board_with_lanes(&pg, seeded.tenant_id, &project, "feature").await;
    let cadence: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'pi', 'PI 1', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&programme).expect("the programme id"))
    .bind(json!({"board_id": board.to_string(), "card_type_code": "feature"}))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the PI cadence");
    approve_plan(&pg, seeded.tenant, cadence).await;
    let first = backlog(&pg, seeded.tenant_id, &project, "first", (3, 1, 1, 1)).await;
    let second = backlog(&pg, seeded.tenant_id, &project, "second", (1, 0, 0, 1)).await;

    let (status, body) = running
        .invoke(
            "cadences.plan",
            TOKEN,
            json!({"cadence_id": cadence}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["card_ids"]
            .as_array()
            .expect("the drafted cards")
            .len(),
        2,
        "{body}"
    );
    for node in [first, second] {
        let planned: Option<Uuid> = sqlx::query_scalar(
            "SELECT planned_cadence_id FROM wbs_node WHERE tenant_id = $1 AND id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(node)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the planning record");
        assert_eq!(
            planned,
            Some(cadence),
            "the selected item names its planning cadence"
        );
    }

    // A later plan over the already-materialised cadence re-selects nothing.
    let third = backlog(&pg, seeded.tenant_id, &project, "third", (9, 9, 9, 1)).await;
    let (status, body) = running
        .invoke(
            "cadences.plan",
            TOKEN,
            json!({"cadence_id": cadence}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        output(&body)["card_ids"]
            .as_array()
            .expect("the plan")
            .is_empty(),
        "a second plan drafts nothing: {body}"
    );
    let unplanned: Option<Uuid> = sqlx::query_scalar(
        "SELECT planned_cadence_id FROM wbs_node WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(third)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the untouched row");
    assert_eq!(unplanned, None, "a materialised plan does not re-select");

    running.shutdown().await;
}

/// @verify=CAD.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_demo_records_one_approval_and_refuses_an_evidenceless_deliverable() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Demo record").await;
    let cadence = create_cadence(&running, &programme, "demo", None).await;
    let project = create_project(&running, "Demo delivery", None).await;
    let (deliverable, version) = create_deliverable(&running, &project, (3, 2, 1, 2)).await;
    let evidence = json!(["doc:increment", "test:acceptance"]);
    let (status, body) = running
        .invoke(
            "wbs.update",
            TOKEN,
            json!({"id": deliverable, "status": "accepted", "evidence": evidence}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "cadences.demo",
            TOKEN,
            json!({"cadence_id": cadence, "deliverable_id": deliverable}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let approval = text(output(&body), "approval_id");
    assert_eq!(output(&body)["evidence"], evidence, "{body}");

    // Exactly one record: a repeat returns the same row.
    let (status, again) = running
        .invoke(
            "cadences.demo",
            TOKEN,
            json!({"cadence_id": cadence, "deliverable_id": deliverable}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{again}");
    assert_eq!(text(output(&again), "approval_id"), approval, "{again}");
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND gate = 'cadences.demo'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the demo records");
    assert_eq!(count, 1, "one demo record per (cadence, deliverable)");

    // An accepted deliverable written with no evidence is refused before a record exists.
    let evidenceless: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, position, kind, title, status, evidence)
         VALUES ($1, $2, 0, 'deliverable', 'accepted without evidence', 'accepted', '[]'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&project).expect("the project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the evidenceless deliverable");
    let (status, body) = running
        .invoke(
            "cadences.demo",
            TOKEN,
            json!({"cadence_id": cadence, "deliverable_id": evidenceless}),
            None,
            None,
            None,
        )
        .await;
    refused(status, &body, "deliverable_id");

    running.shutdown().await;
}

/// @verify=CAD.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_retro_turns_each_finding_into_an_evidenced_lesson() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Retro cycle").await;
    let project = create_project(&running, "Retro delivery", None).await;
    let board = board_with_lanes(&pg, seeded.tenant_id, &project, "retro").await;
    let meta = json!({"board_id": board.to_string(), "card_type_code": "retro"});
    let cadence = create_cadence(&running, &programme, "retro", Some(meta)).await;
    let findings = json!([
        {"key": "F-1", "statement": "Accept with evidence.", "evidence": ["retro:1", "retro:2"]},
        {"key": "F-2", "statement": "Close the loop.", "evidence": ["retro:3", "retro:4"]}
    ]);

    let (status, body) = running
        .invoke(
            "cadences.retro",
            TOKEN,
            json!({"cadence_id": cadence, "findings": findings}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "closed", "{body}");
    let lessons = output(&body)["lessons"].as_array().expect("the lessons");
    assert_eq!(lessons.len(), 2, "{body}");
    for lesson in lessons {
        assert!(
            lesson["evidence"]
                .as_array()
                .is_some_and(|refs| !refs.is_empty()),
            "every lesson carries its evidence: {lesson}"
        );
    }
    let stored: i64 =
        sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1 AND cadence_id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&cadence).expect("the cadence id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the lessons");
    assert_eq!(stored, 2, "one lesson per finding");

    // A finding submitted without evidence is refused.
    let second_cadence = create_cadence(
        &running,
        &programme,
        "retro",
        Some(json!({"board_id": board.to_string(), "card_type_code": "retro"})),
    )
    .await;
    let (status, body) = running
        .invoke(
            "cadences.retro",
            TOKEN,
            json!({
                "cadence_id": second_cadence,
                "findings": [{"key": "F-9", "statement": "No evidence", "evidence": []}],
            }),
            None,
            None,
            None,
        )
        .await;
    refused(status, &body, "findings");

    running.shutdown().await;
}

/// @verify=CAD.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refinement_rescores_wsjf_without_overwriting_the_prior_score() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Refinement").await;
    let project = create_project(&running, "Refinement delivery", Some(&programme)).await;
    let cadence = create_cadence(&running, &programme, "refinement", None).await;
    let (item, _) = create_deliverable(&running, &project, (3, 2, 1, 2)).await;

    let (status, body) = running
        .invoke(
            "cadences.refine",
            TOKEN,
            json!({"cadence_id": cadence, "item_ids": [item]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let refined = &output(&body)["items"][0];
    assert_eq!(refined["score"].as_f64(), Some(3.0), "{body}");
    assert!(refined["prior_score"].is_null(), "{body}");

    // The inputs change; the next refinement recomputes and keeps the prior score recorded.
    // The refinement appended to the item's audit, so its row version moved: re-read the If-Match.
    let (status, body) = running
        .invoke("wbs.get", TOKEN, json!({"id": item}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let version = output(&body)["version"].as_i64().expect("a version");
    let (status, body) = running
        .invoke(
            "wbs.update",
            TOKEN,
            json!({
                "id": item,
                "business_value": 6,
                "time_criticality": 2,
                "risk_reduction": 2,
                "job_size": 2
            }),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "cadences.refine",
            TOKEN,
            json!({"cadence_id": cadence, "item_ids": [item]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let refined = &output(&body)["items"][0];
    assert_eq!(refined["score"].as_f64(), Some(5.0), "{body}");
    assert_eq!(refined["prior_score"].as_f64(), Some(3.0), "{body}");
    let history = sqlx::query_scalar::<_, Value>(
        "SELECT meta->'wsjf_history' FROM wbs_node WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&item).expect("the item id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the refinement history");
    let entries = history.as_array().expect("the audit history");
    assert_eq!(entries.len(), 2, "both refinements are recorded: {history}");
    assert_eq!(entries[0]["score"].as_f64(), Some(3.0), "{history}");
    assert_eq!(entries[1]["score"].as_f64(), Some(5.0), "{history}");

    running.shutdown().await;
}

/// @verify=CAD.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_demo_record_is_the_approval_row_and_the_credit_verbs_are_reconciled() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Demo reconciliation").await;
    let cadence = create_cadence(&running, &programme, "demo", None).await;
    let project = create_project(&running, "Demo reconciliation delivery", None).await;
    let (deliverable, version) = create_deliverable(&running, &project, (3, 2, 1, 2)).await;
    let evidence = json!(["doc:increment", "test:acceptance"]);
    let (status, body) = running
        .invoke(
            "wbs.update",
            TOKEN,
            json!({"id": deliverable, "status": "accepted", "evidence": evidence}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "cadences.demo",
            TOKEN,
            json!({"cadence_id": cadence, "deliverable_id": deliverable}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let approval = text(output(&body), "approval_id");

    // The credit verb reads the same record; it writes no `programme_demo_credit` row.
    let (status, body) = running
        .invoke(
            "cadences.credit_demo",
            TOKEN,
            json!({"cadence_id": cadence, "deliverable_id": deliverable}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(text(output(&body), "id"), approval, "{body}");
    assert_eq!(output(&body)["evidence"], evidence, "{body}");

    let (status, body) = running
        .invoke(
            "cadences.credit_list",
            TOKEN,
            json!({"cadence_id": cadence}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let credits = output(&body)["items"].as_array().expect("a page");
    assert_eq!(credits.len(), 1, "{body}");
    assert_eq!(credits[0]["id"], json!(approval), "{body}");

    let legacy: i64 =
        sqlx::query_scalar("SELECT count(*) FROM programme_demo_credit WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the superseded credits");
    assert_eq!(
        legacy, 0,
        "the record travels the approval row; programme_demo_credit is superseded (ADR 0030 §4)"
    );

    running.shutdown().await;
}

/// The first board of a project by position — the board `projects.create` creates.
async fn project_board_id(pg: &support::Pg, tenant: Uuid, project: &str) -> Uuid {
    sqlx::query_scalar(
        "SELECT id FROM board
          WHERE tenant_id = $1 AND project_id = $2
          ORDER BY position, id
          LIMIT 1",
    )
    .bind(tenant)
    .bind(Uuid::parse_str(project).expect("the project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the project's first board")
}

/// @verify=PS2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn materialisation_scopes_card_to_node_project() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "PI project scope").await;
    let project_a = create_project(&running, "Scope A", Some(&programme)).await;
    let project_b = create_project(&running, "Scope B", Some(&programme)).await;
    authorise_project(&pg, &running, &seeded, &project_b, &programme).await;
    let board_a = project_board_id(&pg, seeded.tenant_id, &project_a).await;
    let cadence: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'pi', 'PI 1', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&programme).expect("the programme id"))
    .bind(json!({
        "board_id": board_a.to_string(),
        "card_type_code": "feature",
    }))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the PI cadence");
    approve_plan(&pg, seeded.tenant, cadence).await;
    let node = backlog(
        &pg,
        seeded.tenant_id,
        &project_b,
        "project B deliverable",
        (3, 1, 1, 1),
    )
    .await;

    let (status, body) = running
        .invoke(
            "cadences.plan",
            TOKEN,
            json!({"cadence_id": cadence}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let card_ids = output(&body)["card_ids"]
        .as_array()
        .expect("the drafted cards");
    assert_eq!(card_ids.len(), 1, "{body}");
    let card_id = Uuid::parse_str(card_ids[0].as_str().expect("a card id")).expect("card uuid");

    let card_project: Uuid = sqlx::query_scalar(
        "SELECT b.project_id
           FROM card c
           JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
          WHERE c.tenant_id = $1 AND c.id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(card_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the card's board project");
    assert_eq!(
        card_project,
        Uuid::parse_str(&project_b).expect("the project id"),
        "the deliverable's card is created on project B's board"
    );
    let linked_node: Option<Uuid> = sqlx::query_scalar(
        "SELECT (meta ->> 'wbs_node_id')::uuid
           FROM card
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(card_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the card's node link");
    assert_eq!(linked_node, Some(node), "the card names its WBS node");

    let (status, run) = running
        .invoke(
            "runs.create",
            TOKEN,
            json!({"card_id": card_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{run}");
    assert_eq!(
        text(output(&run), "project_id"),
        project_b,
        "a run created from the card belongs to project B: {run}"
    );

    running.shutdown().await;
}

/// @verify=PS2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cross_project_selection_keeps_projects() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "PI cross project").await;
    let project_a = create_project(&running, "Cross A", Some(&programme)).await;
    let project_b = create_project(&running, "Cross B", Some(&programme)).await;
    let board_a = project_board_id(&pg, seeded.tenant_id, &project_a).await;
    let cadence: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'pi', 'PI 1', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&programme).expect("the programme id"))
    .bind(json!({
        "board_id": board_a.to_string(),
        "card_type_code": "feature",
    }))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the PI cadence");
    approve_plan(&pg, seeded.tenant, cadence).await;
    let node_a = backlog(
        &pg,
        seeded.tenant_id,
        &project_a,
        "A deliverable",
        (3, 1, 1, 1),
    )
    .await;
    let node_b = backlog(
        &pg,
        seeded.tenant_id,
        &project_b,
        "B deliverable",
        (2, 1, 1, 1),
    )
    .await;

    let (status, body) = running
        .invoke(
            "cadences.plan",
            TOKEN,
            json!({"cadence_id": cadence}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["card_ids"]
            .as_array()
            .expect("the drafted cards")
            .len(),
        2,
        "both projects draft in one materialisation: {body}"
    );

    let pairs: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT n.project_id, b.project_id
           FROM wbs_node n
           JOIN card c ON c.tenant_id = n.tenant_id AND c.id = n.card_id
           JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
          WHERE n.tenant_id = $1 AND n.id = ANY($2)
          ORDER BY n.title",
    )
    .bind(seeded.tenant_id)
    .bind(vec![node_a, node_b])
    .fetch_all(&pg.super_pool)
    .await
    .expect("read each node's project and card board project");
    assert_eq!(pairs.len(), 2, "each selected node carries a card");
    for (node_project, board_project) in &pairs {
        assert_eq!(
            node_project, board_project,
            "each card's board belongs to its node's project"
        );
    }
    let mut names: Vec<Uuid> = pairs
        .iter()
        .map(|(node_project, _)| *node_project)
        .collect();
    names.sort();
    let mut expected = vec![
        Uuid::parse_str(&project_a).expect("project A id"),
        Uuid::parse_str(&project_b).expect("project B id"),
    ];
    expected.sort();
    assert_eq!(names, expected, "both projects' deliverables were carded");

    running.shutdown().await;
}

/// A deliverable whose owning project has no board is never carded on another project's board:
/// materialisation refuses instead of falling back to the cadence's configured board.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn boardless_project_deliverable_is_never_carded_on_another_board() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "PI boardless").await;
    let project_a = create_project(&running, "Boardless A", Some(&programme)).await;
    let board_a = project_board_id(&pg, seeded.tenant_id, &project_a).await;
    let cadence: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'pi', 'PI 1', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&programme).expect("the programme id"))
    .bind(json!({
        "board_id": board_a.to_string(),
        "card_type_code": "feature",
    }))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the PI cadence");
    approve_plan(&pg, seeded.tenant, cadence).await;

    // Project B is in the programme but has no board of its own.
    let project_b: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Boardless B', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("BLESS-{}", Uuid::now_v7().simple()))
    .bind(Uuid::parse_str(&programme).expect("the programme id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the boardless project");
    let boardless_node = backlog(
        &pg,
        seeded.tenant_id,
        &project_b.to_string(),
        "boardless deliverable",
        (9, 1, 1, 1),
    )
    .await;
    let node_a = backlog(
        &pg,
        seeded.tenant_id,
        &project_a,
        "A deliverable",
        (1, 0, 0, 1),
    )
    .await;

    let (status, body) = running
        .invoke(
            "cadences.plan",
            TOKEN,
            json!({"cadence_id": cadence}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 404,
        "a boardless owning project refuses the plan: {body}"
    );
    assert_eq!(body["type"], "not_found", "{body}");

    // Nothing was committed to another project's board (or anywhere else on refusal).
    let on_other_board: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM card c
           JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
          WHERE c.tenant_id = $1 AND b.project_id = $2 AND c.meta ->> 'wbs_node_id' = $3",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&project_a).expect("project A id"))
    .bind(boardless_node.to_string())
    .fetch_one(&pg.super_pool)
    .await
    .expect("count cards on project A's board for the boardless node");
    assert_eq!(on_other_board, 0, "no card on project A's board");
    let anywhere: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM card
          WHERE tenant_id = $1 AND meta ->> 'wbs_node_id' = $2",
    )
    .bind(seeded.tenant_id)
    .bind(boardless_node.to_string())
    .fetch_one(&pg.super_pool)
    .await
    .expect("count cards for the boardless node");
    assert_eq!(anywhere, 0, "no card for the boardless deliverable");
    let linked: Option<Uuid> =
        sqlx::query_scalar("SELECT card_id FROM wbs_node WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(boardless_node)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the boardless node's card link");
    assert_eq!(linked, None, "the boardless deliverable stays uncarded");
    let linked_a: Option<Uuid> =
        sqlx::query_scalar("SELECT card_id FROM wbs_node WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(node_a)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read project A's node card link");
    assert_eq!(
        linked_a, None,
        "the refusal rolls the whole materialisation back"
    );
    let state: String = sqlx::query_scalar("SELECT state FROM programme_cadence WHERE id = $1")
        .bind(cadence)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the cadence state");
    assert_eq!(state, "planned", "the cadence stays un-materialised");

    running.shutdown().await;
}

/// @verify=UF8.1 — one drafted project's refused start handoff (`409 blocked_by`) keeps every
/// drafted card and records that project's pending start instead of rolling the plan back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cadence_plan_keeps_drafts_when_one_handoff_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "PI refused handoff").await;
    let project_a = create_project(&running, "Blocker A", Some(&programme)).await;
    let project_b = create_project(&running, "Blocked B", Some(&programme)).await;
    // The blocked project passes the active and tranche start gates, so its handoff reaches the
    // typed dependency gate and is refused `409 blocked_by`.
    authorise_project(&pg, &running, &seeded, &project_b, &programme).await;
    let (status, edge) = running
        .invoke(
            "project_dependencies.create",
            TOKEN,
            json!({
                "from_project": &project_a,
                "to_project": &project_b,
                "kind": "blocks",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{edge}");

    let board_a = project_board_id(&pg, seeded.tenant_id, &project_a).await;
    let cadence: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'pi', 'PI 1', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&programme).expect("the programme id"))
    .bind(json!({
        "board_id": board_a.to_string(),
        "card_type_code": "feature",
    }))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the PI cadence");
    approve_plan(&pg, seeded.tenant, cadence).await;
    let node_a = backlog(
        &pg,
        seeded.tenant_id,
        &project_a,
        "A deliverable",
        (3, 1, 1, 1),
    )
    .await;
    let node_b = backlog(
        &pg,
        seeded.tenant_id,
        &project_b,
        "B deliverable",
        (2, 1, 1, 1),
    )
    .await;

    let (status, body) = running
        .invoke(
            "cadences.plan",
            TOKEN,
            json!({"cadence_id": cadence}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "materialised", "{body}");
    assert_eq!(
        output(&body)["card_ids"]
            .as_array()
            .expect("the drafted cards")
            .len(),
        2,
        "both projects' deliverables are drafted: {body}"
    );

    // Cards are drafted for both projects, each on its own project's board.
    for (node, project) in [(node_a, &project_a), (node_b, &project_b)] {
        let card: Option<Uuid> =
            sqlx::query_scalar("SELECT card_id FROM wbs_node WHERE tenant_id = $1 AND id = $2")
                .bind(seeded.tenant_id)
                .bind(node)
                .fetch_one(&pg.super_pool)
                .await
                .expect("read the node's drafted card");
        let card = card.unwrap_or_else(|| panic!("node {node} was not carded: {body}"));
        let card_project: Uuid = sqlx::query_scalar(
            "SELECT b.project_id
               FROM card c
               JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
              WHERE c.tenant_id = $1 AND c.id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(card)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the card's board project");
        assert_eq!(
            card_project,
            Uuid::parse_str(project).expect("the project id"),
            "the card sits on its own project's board"
        );
    }

    let meta: Value =
        sqlx::query_scalar("SELECT meta FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&project_b).expect("the blocked project id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the blocked project's meta");
    assert_eq!(meta["start_state"], "pending", "{meta}");
    assert_eq!(meta["start_reason"], "blocked_by", "{meta}");
    assert!(
        meta["start_detail"]
            .as_str()
            .unwrap_or_default()
            .contains("blocked by"),
        "the pending start names the refusal: {meta}"
    );

    let state: String =
        sqlx::query_scalar("SELECT state FROM programme_cadence WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(cadence)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the cadence state");
    assert_eq!(state, "materialised", "the cadence still materialises");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND aggregate_type = 'programme_cadence' AND aggregate_id = $2
            AND payload ->> 'op' = 'planned'",
    )
    .bind(seeded.tenant_id)
    .bind(cadence)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the planned events");
    assert_eq!(events, 1, "the plan emits its planned event");

    running.shutdown().await;
}
