//! SPEC_V2 §5.8 (D69) / conveyor#2701: `wip.pull` hands each moved non-start card to the
//! existing delivery run-admission path — a queued run and its `run.execute` job with
//! `meta.delivery = {state: "started", run_id}` — or leaves it in Active with a named pending
//! reason (`work_package_dor_unmet`), so no pulled card is silently parked.
//!
//! `cargo test -p conveyor-actions --test wip_handoff`.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store::begin_scoped;
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx,
    job_create_tx, job_release_publish_tx,
};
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

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

/// A standalone delivery project, its board, and its intake and active lanes.
async fn project_board_and_lanes(running: &support::Running) -> (String, String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Wip handoff {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({"id": &board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lists = output(&board)["lists"]
        .as_array()
        .expect("the board's lanes");
    let lane = |kind: &str| {
        lists
            .iter()
            .find(|row| row["list"]["kind"] == kind)
            .map(|row| text(&row["list"], "id"))
            .unwrap_or_else(|| panic!("no {kind} lane in {board}"))
    };
    (project_id, board_id, lane("intake"), lane("active"))
}

/// A `delivery` card type and the matrix row letting it move `intake → active`.
async fn seed_delivery_card_type(pg: &support::Pg, seeded: &support::Seeded) {
    sqlx::query(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'delivery', 'Delivery')
         ON CONFLICT (tenant_id, code) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the delivery card type");
    sqlx::query(
        "UPDATE catalogue_entry
            SET meta = jsonb_set(meta, '{matrix,delivery}',
                                 '{\"intake\": [\"active\"], \"active\": [\"done\"]}'::jsonb)
          WHERE tenant_id = $1 AND kind = 'project_type' AND code = 'delivery'",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("the delivery matrix");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
}

/// One active `internal_agent` binding on a fresh job/release, as the product creates it.
///
/// A `delivery` card must name a binding to enter Active (`cards.move` refuses `422
/// card_unassigned`), and the bound run needs the binding's declared spend ceiling (D45).
async fn seed_binding(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let nonce = Uuid::now_v7().simple().to_string();
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let industry = industry_create_tx(
        &mut tx,
        tenant,
        &NewIndustry {
            key: format!("ind-wip-{nonce}"),
            name: "Industry".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("industry");
    let department_name = format!("delivery-{nonce}");
    let department = conveyor_store::actions::department_create(
        &mut tx,
        tenant,
        &conveyor_store::actions::NewDepartment {
            name: &department_name,
            parent_id: None,
            industry_id: Some(industry.id),
            ordinal: Some(1),
            is_primary: true,
        },
    )
    .await
    .expect("department");
    let job = job_create_tx(
        &mut tx,
        tenant,
        &NewJob {
            job_key: format!("wip_handoff_{nonce}"),
            industry_id: industry.id,
            family: "engineering".to_owned(),
            title: "Wip handoff binding job".to_owned(),
            status: "active".to_owned(),
            definition: json!({
                "executor_kind": "internal_agent",
                "charter": "prove the delivery binding"
            }),
            meta: json!({}),
            departments: vec![PlacementIn {
                department_id: department.id,
                ordinal: 1,
                is_primary: true,
            }],
        },
    )
    .await
    .expect("job");
    let release = job_release_publish_tx(&mut tx, tenant, job.id)
        .await
        .expect("release");
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, $2, 'Wip handoff binding', 'active') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("cap.wip.{nonce}"))
    .fetch_one(&mut *tx)
    .await
    .expect("capability");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, allowed_actions,
              max_iterations, timeout_secs)
         VALUES ($1, $2, $3, 'tool_agent', 'active', 'router/medium', 'agent@1', '{}', 3, 60)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(capability)
    .bind(format!("wip_binding_{nonce}"))
    .fetch_one(&mut *tx)
    .await
    .expect("agent");
    let binding = job_binding_create_tx(
        &mut tx,
        tenant,
        &NewBinding {
            job_id: job.id,
            release_id: release.id,
            executor_kind: ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(agent),
            capability_id: Some(capability),
            meta: json!({"limits": {"cost_budget_usd": 1.0}}),
            status: BindingStatus::Active,
        },
        &Registry::builtin(),
    )
    .await
    .expect("binding");
    tx.commit().await.expect("commit");
    binding.id
}

async fn create_card(
    running: &support::Running,
    board: &str,
    lane: &str,
    card_type: &str,
    job_binding_id: Option<&str>,
) -> String {
    let mut input = json!({
        "board_id": board,
        "list_id": lane,
        "name": format!("Handoff card {}", Uuid::now_v7().simple()),
        "card_type_code": card_type,
    });
    if let Some(binding) = job_binding_id {
        input["job_binding_id"] = json!(binding);
    }
    let (status, body) = running
        .invoke("cards.create", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

fn ready_dor() -> Value {
    json!({
        "independent": {"met": true, "evidence": "no blocked-by link"},
        "negotiable": {"met": true, "evidence": "outcome fixed; approach settled at delivery"},
        "valuable": {"met": true, "evidence": "the story's so-that names the benefit"},
        "estimable": {"met": true, "evidence": "baseline and every file are named"},
        "small": {"met": true, "evidence": "one work package, one run"},
        "testable": {"met": true, "evidence": "every scenario carries @verify"},
    })
}

async fn put_spec(running: &support::Running, card: &str, dor: Value) -> (u16, Value) {
    running
        .invoke(
            "cards.spec_put",
            TOKEN,
            json!({
                "card_id": card,
                "story_persona": "a delivery team",
                "story_action": "the work package to carry its acceptance",
                "story_benefit": "done is judged per scenario, not by a checkbox",
                "feature": "Feature: the work package\n  @verify=W1\n  Scenario: the one part\n    Given a work package\n    When it runs\n    Then it is judged\n",
                "dor": dor,
            }),
            None,
            None,
            None,
        )
        .await
}

async fn cards_get(running: &support::Running, card: &str) -> Value {
    let (status, body) = running
        .invoke("cards.get", TOKEN, json!({"id": card}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    body
}

async fn wip_pull(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    board: &str,
) -> conveyor_actions::board::pull::PullOutcome {
    conveyor_actions::board::pull::wip_pull(
        &pg.runtime,
        "conveyor",
        tenant,
        Uuid::parse_str(board).expect("board id"),
    )
    .await
    .expect("wip.pull")
}

async fn card_lane(pg: &support::Pg, tenant_id: Uuid, card: &str) -> String {
    sqlx::query_scalar(
        "SELECT l.kind FROM card c
           JOIN list l ON l.tenant_id = c.tenant_id AND l.id = c.list_id
          WHERE c.tenant_id = $1 AND c.id = $2",
    )
    .bind(tenant_id)
    .bind(Uuid::parse_str(card).expect("card id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the card's lane")
}

/// `(run id, status, process id)` for every run on the card.
async fn runs_for_card(
    pg: &support::Pg,
    tenant_id: Uuid,
    card: &str,
) -> Vec<(Uuid, String, Option<Uuid>)> {
    sqlx::query_as(
        "SELECT id, status, process_id FROM run
          WHERE tenant_id = $1 AND card_id = $2
          ORDER BY id",
    )
    .bind(tenant_id)
    .bind(Uuid::parse_str(card).expect("card id"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the card's runs")
}

/// `(job id, status)` for every `run.execute` job driving a run on the card.
async fn run_execute_jobs_for_card(
    pg: &support::Pg,
    tenant_id: Uuid,
    card: &str,
) -> Vec<(Uuid, String)> {
    sqlx::query_as(
        "SELECT j.id, j.status FROM job j
          WHERE j.tenant_id = $1 AND j.kind = 'run.execute'
            AND j.payload->>'run_id' IN (
                SELECT r.id::text FROM run r
                 WHERE r.tenant_id = $1 AND r.card_id = $2
            )",
    )
    .bind(tenant_id)
    .bind(Uuid::parse_str(card).expect("card id"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the card's run.execute jobs")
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

/// Put a programme-bound project in an authorised tranche and activate it.
async fn authorise_and_activate_project(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project_id: &str,
) {
    let project_uuid = Uuid::parse_str(project_id).expect("project uuid");
    let programme_uuid: Uuid =
        sqlx::query_scalar("SELECT programme_id FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(project_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the project's programme");
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, name, state)
         VALUES ($1, $2, 1, 'Tranche 1', 'authorised') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme_uuid)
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
    .bind(project_uuid)
    .execute(&pg.super_pool)
    .await
    .expect("name the project's tranche");
    let (status, activated) = running
        .invoke(
            "projects.activate",
            TOKEN,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{activated}");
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

/// @verify=WIPHANDOFF.1 — pulling an eligible work-package card hands it to its delivery run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wip_pull_hands_ready_work_package_to_delivery_run() {
    let (pg, running, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let binding = seed_binding(&pg, seeded.tenant).await;
    let binding_id = binding.to_string();
    let (_project, board, intake, _active) = project_board_and_lanes(&running).await;
    let card = create_card(&running, &board, &intake, "delivery", Some(&binding_id)).await;
    let (status, spec) = put_spec(&running, &card, ready_dor()).await;
    assert_eq!(status, 200, "{spec}");

    let outcome = wip_pull(&pg, seeded.tenant, &board).await;
    assert!(
        outcome.moved >= 1,
        "the work-package card moved to active: {outcome:?}"
    );
    assert!(
        outcome.started >= 1,
        "an INVEST-ready work-package card is handed to delivery: {outcome:?}"
    );
    assert_eq!(
        card_lane(&pg, seeded.tenant_id, &card).await,
        "active",
        "wip.pull moved the card into Active"
    );

    let runs = runs_for_card(&pg, seeded.tenant_id, &card).await;
    assert_eq!(runs.len(), 1, "exactly one delivery run on the card");
    let (run_id, status, process_id) = &runs[0];
    assert_eq!(status, "queued", "the delivery run is queued");
    assert_eq!(*process_id, None, "a delivery run, not a process run");

    let jobs = run_execute_jobs_for_card(&pg, seeded.tenant_id, &card).await;
    assert_eq!(
        jobs.len(),
        1,
        "the queued delivery run has its run.execute job enqueued"
    );
    assert_eq!(jobs[0].1, "pending", "the run.execute job is queued");

    let view = cards_get(&running, &card).await;
    let delivery = &output(&view)["card"]["meta"]["delivery"];
    assert_eq!(
        delivery["state"], "started",
        "the card's meta.delivery names the started delivery run: {view}"
    );
    let expected_run = run_id.to_string();
    assert_eq!(
        delivery["run_id"].as_str(),
        Some(expected_run.as_str()),
        "meta.delivery names the run id: {view}"
    );
    running.shutdown().await;
}

/// @verify=COACHHO.27 — a card with an open coach question is not delivered: it keeps its place in
/// intake, and the pull after the answer delivers it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_card_with_an_open_coach_question_is_not_delivered() {
    let (pg, running, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let binding = seed_binding(&pg, seeded.tenant).await.to_string();
    let (_project, board, intake, _active) = project_board_and_lanes(&running).await;
    let card = create_card(&running, &board, &intake, "delivery", Some(&binding)).await;
    let (status, spec) = put_spec(&running, &card, ready_dor()).await;
    assert_eq!(status, 200, "{spec}");
    let question = open_question(&pg, seeded.tenant, &card).await;

    let outcome = wip_pull(&pg, seeded.tenant, &board).await;
    assert!(
        runs_for_card(&pg, seeded.tenant_id, &card).await.is_empty(),
        "no run starts while the question is open"
    );
    assert!(outcome.skipped >= 1, "the card is held: {outcome:?}");
    assert_eq!(card_lane(&pg, seeded.tenant_id, &card).await, "intake");

    answer(&running, question, "approve").await;
    wip_pull(&pg, seeded.tenant, &board).await;
    assert_eq!(card_lane(&pg, seeded.tenant_id, &card).await, "active");
    assert_eq!(runs_for_card(&pg, seeded.tenant_id, &card).await.len(), 1);
    running.shutdown().await;
}

/// The question the coach has open about a card, as a row.
async fn open_question(pg: &support::Pg, tenant: TenantId, card: &str) -> Uuid {
    let mut ask = conveyor_store::approval::NewApproval::new("coach.ask_owner", "human_approval");
    ask.card_id = Some(Uuid::parse_str(card).expect("card"));
    ask.meta = json!({"description": "Should this card go on?"});
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let ask = conveyor_store::approval::insert_approval_tx(&mut tx, tenant, &ask)
        .await
        .expect("the open question");
    tx.commit().await.expect("commit the question");
    ask.id
}

/// Answer a question as the signed-in person.
async fn answer(running: &support::Running, question: Uuid, decision: &str) {
    let (status, body) = running
        .invoke(
            "approvals.decide",
            TOKEN,
            json!({"approval_id": question, "decision": decision, "note": "decided"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

/// @verify=COACHHO.34 — a card whose question was answered no stays in intake at every pull and
/// takes no slot from the card behind it, until a person starts it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_card_answered_no_stays_in_intake() {
    let (pg, running, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let binding = seed_binding(&pg, seeded.tenant).await.to_string();
    let (_project, board, intake, active) = project_board_and_lanes(&running).await;
    let held = create_card(&running, &board, &intake, "delivery", Some(&binding)).await;
    let free = create_card(&running, &board, &intake, "delivery", Some(&binding)).await;
    for card in [&held, &free] {
        let (status, spec) = put_spec(&running, card, ready_dor()).await;
        assert_eq!(status, 200, "{spec}");
    }
    // The project's own start card may wait in intake too; one slot is left for these two.
    sqlx::query(
        "UPDATE card SET archived_at = now()
          WHERE tenant_id = $1 AND board_id = $2 AND NOT (id = ANY($3))",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&board).expect("board"))
    .bind(vec![
        Uuid::parse_str(&held).expect("card"),
        Uuid::parse_str(&free).expect("card"),
    ])
    .execute(&pg.super_pool)
    .await
    .expect("only these two cards wait");
    sqlx::query("UPDATE list SET wip_limit = 1 WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&active).expect("the active lane"))
        .execute(&pg.super_pool)
        .await
        .expect("one slot");
    let question = open_question(&pg, seeded.tenant, &held).await;
    answer(&running, question, "reject").await;

    wip_pull(&pg, seeded.tenant, &board).await;
    assert_eq!(card_lane(&pg, seeded.tenant_id, &free).await, "active");
    assert_eq!(card_lane(&pg, seeded.tenant_id, &held).await, "intake");
    sqlx::query("UPDATE list SET wip_limit = NULL WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&active).expect("the active lane"))
        .execute(&pg.super_pool)
        .await
        .expect("room again");
    let outcome = wip_pull(&pg, seeded.tenant, &board).await;
    assert_eq!(outcome.skipped, 1, "the card is held: {outcome:?}");
    assert_eq!(card_lane(&pg, seeded.tenant_id, &held).await, "intake");
    assert!(
        runs_for_card(&pg, seeded.tenant_id, &held).await.is_empty(),
        "no run starts after a no"
    );

    let (status, body) = running
        .invoke(
            "runs.create",
            TOKEN,
            json!({"card_id": held}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "a person starts it: {body}");
    assert_eq!(runs_for_card(&pg, seeded.tenant_id, &held).await.len(), 1);
    running.shutdown().await;
}

/// Conveyor's own pull fills Doing up to the limit that is set on the list, and takes no card more:
/// with the list full every waiting card stays in intake, and one free place takes one card.
///
/// @verify=DOINGLIM.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pull_fills_doing_to_its_limit_and_no_further() {
    let (pg, running, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let binding = seed_binding(&pg, seeded.tenant).await.to_string();
    let (_project, board, intake, active) = project_board_and_lanes(&running).await;
    let doing = create_card(&running, &board, &active, "delivery", Some(&binding)).await;
    let first = create_card(&running, &board, &intake, "delivery", Some(&binding)).await;
    let second = create_card(&running, &board, &intake, "delivery", Some(&binding)).await;
    for card in [&first, &second] {
        let (status, spec) = put_spec(&running, card, ready_dor()).await;
        assert_eq!(status, 200, "{spec}");
    }
    // The project's own start card is not part of this board's count.
    sqlx::query(
        "UPDATE card SET archived_at = now()
          WHERE tenant_id = $1 AND board_id = $2 AND NOT (id = ANY($3))",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&board).expect("board"))
    .bind(
        [&doing, &first, &second]
            .map(|card| Uuid::parse_str(card).expect("card"))
            .to_vec(),
    )
    .execute(&pg.super_pool)
    .await
    .expect("only these three cards are on the board");

    set_limit(&pg, &running, seeded.tenant_id, &active, 1).await;
    let outcome = wip_pull(&pg, seeded.tenant, &board).await;
    assert_eq!(
        (outcome.limit, outcome.busy, outcome.moved),
        (Some(1), 1, 0),
        "a full list takes no card: {outcome:?}"
    );
    assert_eq!(card_lane(&pg, seeded.tenant_id, &first).await, "intake");
    assert_eq!(card_lane(&pg, seeded.tenant_id, &second).await, "intake");

    set_limit(&pg, &running, seeded.tenant_id, &active, 2).await;
    let outcome = wip_pull(&pg, seeded.tenant, &board).await;
    assert_eq!(outcome.moved, 1, "one free place, one card: {outcome:?}");
    assert_eq!(card_lane(&pg, seeded.tenant_id, &first).await, "active");
    assert_eq!(card_lane(&pg, seeded.tenant_id, &second).await, "intake");

    let outcome = wip_pull(&pg, seeded.tenant, &board).await;
    assert_eq!(outcome.moved, 0, "the list is full again: {outcome:?}");
    assert_eq!(card_lane(&pg, seeded.tenant_id, &second).await, "intake");
    running.shutdown().await;
}

/// Set the limit of a list as a person does.
async fn set_limit(
    pg: &support::Pg,
    running: &support::Running,
    tenant_id: Uuid,
    list: &str,
    limit: i32,
) {
    let version: i64 =
        sqlx::query_scalar("SELECT version FROM list WHERE tenant_id = $1 AND id = $2")
            .bind(tenant_id)
            .bind(Uuid::parse_str(list).expect("the list"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the list's version");
    let (status, body) = running
        .invoke(
            "lists.update",
            TOKEN,
            json!({"id": list, "wip_limit": limit}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

/// @verify=COACHHO.35 — every way to start a card's run follows the same rule. While a question is
/// open nobody starts it, and the refusal shows the question. After a no only a person does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_start_of_a_card_respects_the_coach_question() {
    let (pg, running, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let binding = seed_binding(&pg, seeded.tenant).await.to_string();
    let (project, board, intake, _active) = project_board_and_lanes(&running).await;
    let artifact: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact (tenant_id, phase_code, plateau, artifact_kind, title)
         VALUES ($1, 'a', 'psa', 'catalog', 'Handoff input') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the handoff's artefact");
    let (status, workflow) = running
        .invoke(
            "workflows.create",
            TOKEN,
            json!({
                "key": "coach.held",
                "title": "Read the card",
                "definition": {
                    "schema": 1,
                    "nodes": [{
                        "id": "read",
                        "kind": "action",
                        "action": "cards.get",
                        "input_template": {"id": "{{card.id}}"},
                    }],
                    "edges": [],
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{workflow}");
    let workflow = text(output(&workflow), "workflow_id");
    let (status, body) = running
        .invoke(
            "workflows.publish",
            TOKEN,
            json!({"workflow_id": &workflow}),
            Some("1"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    for action in ["runs.create", "cards.assign", "workflow_runs.start"] {
        let card = create_card(&running, &board, &intake, "delivery", Some(&binding)).await;
        let (status, spec) = put_spec(&running, &card, ready_dor()).await;
        assert_eq!(status, 200, "{spec}");
        let view = cards_get(&running, &card).await;
        let version = output(&view)["card"]["version"].as_i64().expect("version");
        let input = match action {
            "runs.create" => json!({"card_id": card}),
            "cards.assign" => json!({
                "card_id": card,
                "job_binding_id": binding,
                "note": "Take this card.",
                "acceptance": ["it is done"],
                "artifact_ids": [artifact],
            }),
            _ => json!({"workflow_id": workflow, "project_id": project, "card_id": card}),
        };
        let start = |actor_kind: &'static str| {
            let input = input.clone();
            let (pool, tenant, user) = (pg.runtime.clone(), seeded.tenant, seeded.user_id);
            async move {
                conveyor_actions::invoke(
                    &pool,
                    conveyor_actions::registry(),
                    tenant,
                    conveyor_actions::InvokeRequest {
                        credential_alias: None,
                        action: action.to_owned(),
                        input,
                        precondition: (action == "cards.assign")
                            .then_some(conveyor_actions::Precondition::Version(version)),
                        idempotency_key: None,
                        approval_id: None,
                        actor_id: user,
                        actor_kind: actor_kind.to_owned(),
                        role: conveyor_auth::Role::Admin,
                        policy: Default::default(),
                        authority: conveyor_actions::Authority::Internal,
                        request_id: None,
                        trace_id: None,
                        depth: 0,
                        app_key: "conveyor".to_owned(),
                        usage: None,
                    },
                )
                .await
                .map(|_| ())
            }
        };

        let question = open_question(&pg, seeded.tenant, &card).await;
        for actor in ["agent", "service", "user"] {
            let refused = start(actor).await.expect_err("the question is open");
            assert_eq!(refused.code, "coach_ask_pending", "{action} by {actor}");
            assert!(
                refused.detail.contains(&question.to_string())
                    && refused.detail.contains("Should this card go on?"),
                "{action} by {actor} shows the question: {}",
                refused.detail
            );
        }
        answer(&running, question, "reject").await;
        for actor in ["agent", "service"] {
            let refused = start(actor).await.expect_err("the answer was no");
            assert_eq!(refused.code, "coach_answered_no", "{action} by {actor}");
        }
        assert!(
            runs_for_card(&pg, seeded.tenant_id, &card).await.is_empty(),
            "{action}: nothing started"
        );
        start("user")
            .await
            .unwrap_or_else(|error| panic!("{action} by a person: {}", error.detail));
        assert_eq!(
            runs_for_card(&pg, seeded.tenant_id, &card).await.len(),
            1,
            "{action}"
        );
    }
    running.shutdown().await;
}

/// The start card `projects.create` put on the board.
async fn start_card_of(pg: &support::Pg, seeded: &support::Seeded, board: &str) -> Uuid {
    sqlx::query_scalar(
        "SELECT c.id FROM card c
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.tenant_id = $1 AND c.board_id = $2 AND t.code = 'project_start_request_analysis'",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(board).expect("board"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project's start card")
}

/// @verify=COACHHO.43 — resuming a project does not start a card a person said no to; the project
/// says why its start waits.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn resuming_a_project_leaves_its_held_start_card() {
    let (pg, running, seeded) = fixture().await;
    let (project, board, _intake, _active) = project_board_and_lanes(&running).await;
    let start_card = start_card_of(&pg, &seeded, &board).await.to_string();
    let question = open_question(&pg, seeded.tenant, &start_card).await;
    answer(&running, question, "reject").await;
    support::publish_start_process(&running, TOKEN).await;
    for action in ["projects.pause", "projects.activate"] {
        let (status, body) = running
            .invoke(action, TOKEN, json!({"id": &project}), None, None, None)
            .await;
        assert_eq!(status, 200, "{action}: {body}");
    }
    assert!(
        runs_for_card(&pg, seeded.tenant_id, &start_card)
            .await
            .is_empty(),
        "the held card has no run"
    );
    let meta: Value =
        sqlx::query_scalar("SELECT meta FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&project).expect("project"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the project");
    assert!(meta.to_string().contains("coach_answered_no"), "{meta}");
    running.shutdown().await;
}

/// @verify=COACHHO.36 — a held start card is named as the reason its project's start waits; the
/// other cards of the board are still pulled.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_held_start_card_does_not_stop_the_board() {
    let (pg, running, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let binding = seed_binding(&pg, seeded.tenant).await.to_string();
    let (project, board, intake, _active) = project_board_and_lanes(&running).await;
    let start_card = start_card_of(&pg, &seeded, &board).await;
    let question = open_question(&pg, seeded.tenant, &start_card.to_string()).await;
    answer(&running, question, "reject").await;
    let card = create_card(&running, &board, &intake, "delivery", Some(&binding)).await;
    let (status, spec) = put_spec(&running, &card, ready_dor()).await;
    assert_eq!(status, 200, "{spec}");

    wip_pull(&pg, seeded.tenant, &board).await;
    assert_eq!(card_lane(&pg, seeded.tenant_id, &card).await, "active");
    assert_eq!(runs_for_card(&pg, seeded.tenant_id, &card).await.len(), 1);
    let meta: Value =
        sqlx::query_scalar("SELECT meta FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&project).expect("project"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the project");
    assert!(
        meta.to_string().contains("coach_answered_no"),
        "the project says why its start waits: {meta}"
    );
    running.shutdown().await;
}

/// @verify=WIPHANDOFF.2 — an INVEST-unready work-package card is left visibly pending.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wip_pull_leaves_invest_unready_work_package_pending() {
    let (pg, running, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let binding = seed_binding(&pg, seeded.tenant).await;
    let binding_id = binding.to_string();
    let (_project, board, intake, _active) = project_board_and_lanes(&running).await;
    let card = create_card(&running, &board, &intake, "delivery", Some(&binding_id)).await;
    let mut dor = ready_dor();
    dor["independent"]["met"] = json!(false);
    let (status, spec) = put_spec(&running, &card, dor).await;
    assert_eq!(status, 200, "{spec}");

    let outcome = wip_pull(&pg, seeded.tenant, &board).await;
    assert!(
        outcome.moved >= 1,
        "the work-package card moved to active: {outcome:?}"
    );
    assert!(
        outcome.pending >= 1,
        "an INVEST-unready work-package card is recorded pending: {outcome:?}"
    );
    assert_eq!(
        card_lane(&pg, seeded.tenant_id, &card).await,
        "active",
        "the card remains in Active while pending"
    );

    assert!(
        runs_for_card(&pg, seeded.tenant_id, &card).await.is_empty(),
        "no run exists for an INVEST-unready work package"
    );
    assert!(
        run_execute_jobs_for_card(&pg, seeded.tenant_id, &card)
            .await
            .is_empty(),
        "no run.execute job exists for an INVEST-unready work package"
    );

    let view = cards_get(&running, &card).await;
    let delivery = &output(&view)["card"]["meta"]["delivery"];
    assert_eq!(
        delivery["state"], "pending",
        "the card's meta.delivery records a named pending state: {view}"
    );
    assert_eq!(
        delivery["reason"], "work_package_dor_unmet",
        "the pending reason names the DoR refusal: {view}"
    );
    assert!(
        delivery["detail"]
            .as_str()
            .is_some_and(|detail| !detail.trim().is_empty()),
        "the pending state carries a non-empty detail: {view}"
    );
    running.shutdown().await;
}

/// @verify=WIPHANDOFF.3 — the board read reflects the delivery handoff of a materialised card.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wip_pull_board_state_reflects_handoff() {
    let (pg, running, seeded) = fixture().await;
    let programme_id = create_programme(
        &running,
        &format!("Wip handoff programme {}", Uuid::now_v7().simple()),
    )
    .await;
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Wip handoff PI {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
                "programme_id": &programme_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    authorise_and_activate_project(&pg, &running, &seeded, &project_id).await;

    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({"id": &board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let active_id = output(&board)["lists"]
        .as_array()
        .expect("the board's lanes")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .map(|row| text(&row["list"], "id"))
        .expect("the active lane");

    let (status, deliverable) = running
        .invoke(
            "wbs.create",
            TOKEN,
            json!({
                "project_id": &project_id,
                "kind": "deliverable",
                "title": "Cadence delivery increment",
                "business_value": 3,
                "time_criticality": 1,
                "risk_reduction": 1,
                "job_size": 1,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{deliverable}");

    let cadence: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_cadence (tenant_id, programme_id, kind, period, meta)
         VALUES ($1, $2, 'pi', 'PI 1', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&programme_id).expect("programme id"))
    .bind(json!({"board_id": &board_id, "card_type_code": "feature"}))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the PI cadence");
    approve_plan(&pg, seeded.tenant, cadence).await;

    let (status, planned) = running
        .invoke(
            "cadences.plan",
            TOKEN,
            json!({"cadence_id": cadence}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{planned}");
    let card_ids = output(&planned)["card_ids"]
        .as_array()
        .expect("the drafted card ids");
    assert_eq!(
        card_ids.len(),
        1,
        "the cadence materialised one card: {planned}"
    );
    let materialised = card_ids[0].as_str().expect("card id").to_owned();
    assert_eq!(
        card_lane(&pg, seeded.tenant_id, &materialised).await,
        "intake",
        "the materialised card starts in intake"
    );
    support::publish_start_process(&running, TOKEN).await;

    let outcome = wip_pull(&pg, seeded.tenant, &board_id).await;
    assert!(
        outcome.moved >= 1,
        "the materialised card moved to active: {outcome:?}"
    );
    assert!(
        outcome.started >= 1,
        "the materialised card is handed to its delivery run: {outcome:?}"
    );
    assert_eq!(
        card_lane(&pg, seeded.tenant_id, &materialised).await,
        "active",
        "wip.pull moved the materialised card into Active"
    );

    // The board read: the Active lane lists the card and carries it on the card page.
    let (status, read_board) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/boards/{board_id}"),
            Some(TOKEN),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{read_board}");
    let active_count = read_board["lists"]
        .as_array()
        .expect("the board's lanes")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .and_then(|row| row["card_count"].as_i64())
        .expect("the active lane's card count");
    assert!(
        active_count >= 1,
        "the board's Active lane lists the pulled card: {read_board}"
    );
    let (status, page) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/boards/{board_id}/cards?limit=200"),
            Some(TOKEN),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{page}");
    let listed = page["items"]
        .as_array()
        .expect("the board card page")
        .iter()
        .find(|item| item["id"] == materialised.as_str())
        .unwrap_or_else(|| panic!("the materialised card is on the board: {page}"));
    assert_eq!(
        listed["list_id"], active_id,
        "the materialised card is listed in the Active lane: {page}"
    );
    assert_eq!(
        listed["meta"]["delivery"]["state"], "started",
        "the board card read reports the delivery state started: {page}"
    );

    // cards.get reports the same delivery state.
    let view = cards_get(&running, &materialised).await;
    let delivery = &output(&view)["card"]["meta"]["delivery"];
    assert_eq!(
        delivery["state"], "started",
        "cards.get reports its delivery state started: {view}"
    );

    let runs = runs_for_card(&pg, seeded.tenant_id, &materialised).await;
    assert_eq!(runs.len(), 1, "exactly one delivery run on the card");
    let (run_id, status, process_id) = &runs[0];
    assert_eq!(status, "queued", "the delivery run is queued");
    assert_eq!(*process_id, None, "a delivery run, not a process run");
    let expected_run = run_id.to_string();
    assert_eq!(
        delivery["run_id"].as_str(),
        Some(expected_run.as_str()),
        "cards.get names the delivery run: {view}"
    );
    let jobs = run_execute_jobs_for_card(&pg, seeded.tenant_id, &materialised).await;
    assert_eq!(
        jobs.len(),
        1,
        "exactly one delivery run on the card has a run.execute job"
    );
    assert_eq!(
        jobs[0].1, "pending",
        "the run.execute job is queued, not dispatched"
    );
    running.shutdown().await;
}

/// A hard delivery-handoff failure mid-loop restores the cards not yet handed off, while a card
/// already handed off keeps its run and started state.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wip_pull_hard_handoff_error_restores_unhandled_cards() {
    let (pg, running, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let binding = seed_binding(&pg, seeded.tenant).await;
    let binding_id = binding.to_string();
    let (project, board, intake, _active) = project_board_and_lanes(&running).await;
    let first = create_card(&running, &board, &intake, "delivery", Some(&binding_id)).await;
    let second = create_card(&running, &board, &intake, "delivery", Some(&binding_id)).await;
    for card in [&first, &second] {
        let (status, spec) = put_spec(&running, card, ready_dor()).await;
        assert_eq!(status, 200, "{spec}");
    }

    // Place the two delivery cards ahead of the start card so the compensation's remaining
    // suffix holds both the failing card and the start card.
    let start_card: Uuid = sqlx::query_scalar(
        "SELECT c.id
           FROM card c
           JOIN board b ON b.tenant_id = c.tenant_id AND b.id = c.board_id
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.tenant_id = $1 AND b.project_id = $2 AND t.code = $3
            AND c.archived_at IS NULL
          ORDER BY c.id
          LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&project).expect("project uuid"))
    .bind("project_start_request_analysis")
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project's start card");
    let start_card_text = start_card.to_string();
    for (card, position) in [(&first, 1), (&second, 2), (&start_card_text, 3)] {
        sqlx::query("UPDATE card SET position = $3 WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(card).expect("card uuid"))
            .bind(rust_decimal::Decimal::from(position))
            .execute(&pg.super_pool)
            .await
            .expect("order the intake cards");
    }

    // Inject a database failure for the second card's run admission only.
    let failing_uuid = Uuid::parse_str(&second).expect("second card uuid");
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "CREATE FUNCTION wip_handoff_injected_failure() RETURNS trigger
             LANGUAGE plpgsql AS $$
         BEGIN
           IF NEW.card_id = '{failing_uuid}'::uuid THEN
             RAISE EXCEPTION 'injected delivery handoff failure';
           END IF;
           RETURN NEW;
         END
         $$"
    )))
    .execute(&pg.super_pool)
    .await
    .expect("create the failure trigger function");
    sqlx::query(
        "CREATE TRIGGER wip_handoff_injected_failure
           BEFORE INSERT ON run
           FOR EACH ROW EXECUTE FUNCTION wip_handoff_injected_failure()",
    )
    .execute(&pg.super_pool)
    .await
    .expect("create the failure trigger");

    let error = conveyor_actions::board::pull::wip_pull(
        &pg.runtime,
        "conveyor",
        seeded.tenant,
        Uuid::parse_str(&board).expect("board id"),
    )
    .await
    .expect_err("the hard handoff error is surfaced");
    assert_eq!(error.status, 500, "{}", error.detail);

    // The first card was handed off before the failure: it stays in Active with its run.
    assert_eq!(
        card_lane(&pg, seeded.tenant_id, &first).await,
        "active",
        "the already-handed-off card stays in Active"
    );
    let runs = runs_for_card(&pg, seeded.tenant_id, &first).await;
    assert_eq!(
        runs.len(),
        1,
        "the already-handed-off card keeps its delivery run"
    );
    let view = cards_get(&running, &first).await;
    assert_eq!(
        output(&view)["card"]["meta"]["delivery"]["state"],
        "started",
        "the already-handed-off card keeps its started state: {view}"
    );

    // The second card was not handed off: it is back in intake with no run and no delivery meta.
    assert_eq!(
        card_lane(&pg, seeded.tenant_id, &second).await,
        "intake",
        "the unhandled card is restored to intake"
    );
    assert!(
        runs_for_card(&pg, seeded.tenant_id, &second)
            .await
            .is_empty(),
        "the restored card has no run"
    );
    let view = cards_get(&running, &second).await;
    assert!(
        output(&view)["card"]["meta"].get("delivery").is_none(),
        "the restored card carries no delivery state: {view}"
    );

    // The start seam already owns the start card, so the compensation leaves it in Active.
    let start_lane = card_lane(&pg, seeded.tenant_id, &start_card.to_string()).await;
    assert_eq!(
        start_lane, "active",
        "the start card stays where the start seam placed it"
    );
    running.shutdown().await;
}
