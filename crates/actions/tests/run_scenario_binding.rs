//! §5.8's run/step binding (conveyor#1099): a run records the scenario plan it executes and
//! pins the spec version; a step records the keys it verifies and may not name a key outside
//! its run's plan.
//!
//! `cargo test -p conveyor-actions --test run_scenario_binding`.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{Authority, InvokeOutcome, InvokeRequest, Precondition, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

const APP_KEY: &str = "conveyor-test";

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None::<Precondition>,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some(format!("rid-binding-{}", Uuid::now_v7())),
        trace_id: Some("trace-binding".to_owned()),
        depth: 0,
        app_key: APP_KEY.to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    request: InvokeRequest,
) -> Result<InvokeOutcome, conveyor_actions::ActionError> {
    invoke(&pg.runtime, registry(), seeded.tenant, request).await
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    (pg, seeded)
}

/// A delivery project, its board, and the `active` and `done` lanes.
async fn board_and_lanes(pg: &support::Pg, seeded: &support::Seeded) -> (String, String, String) {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "projects.create",
            json!({
                "title": format!("Binding {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery"
            }),
        ),
    )
    .await
    .expect("create the project");
    assert_eq!(created.status, 201, "{}", created.body);
    let project = text(output(&created.body), "id");
    let view = call(
        pg,
        seeded,
        request(seeded.user_id, "projects.get", json!({ "id": project })),
    )
    .await
    .expect("read the project");
    assert_eq!(view.status, 200, "{}", view.body);
    let board_id = text(&output(&view.body)["boards"][0], "id");
    let board = call(
        pg,
        seeded,
        request(seeded.user_id, "boards.get", json!({ "id": board_id })),
    )
    .await
    .expect("read the board");
    assert_eq!(board.status, 200, "{}", board.body);
    let lists = output(&board.body)["lists"]
        .as_array()
        .expect("the board's lanes");
    let lane = |kind: &str| {
        lists
            .iter()
            .find(|row| row["list"]["kind"] == kind)
            .map(|row| text(&row["list"], "id"))
            .unwrap_or_else(|| panic!("no {kind} lane in {}", board.body))
    };
    (board_id, lane("active"), lane("done"))
}

/// A `delivery` card type and the matrix row that lets it move `active → done`.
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

async fn create_delivery_card(
    pg: &support::Pg,
    seeded: &support::Seeded,
    board: &str,
    lane: &str,
) -> String {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "cards.create",
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Binding card {}", Uuid::now_v7().simple()),
                "card_type_code": "delivery"
            }),
        ),
    )
    .await
    .expect("create the card");
    assert_eq!(created.status, 201, "{}", created.body);
    text(output(&created.body), "id")
}

/// The two-scenario feature every test authors; the keys are the stable scenario slugs.
const FEATURE: &str = r#"Feature: the work package

  @verify=V1
  Scenario: the first part
    Given a work package
    When the first part is executed
    Then the first scenario passes

  @verify=V2
  Scenario: the second part
    Given a work package
    When the second part is executed
    Then the second scenario passes
"#;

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

async fn put_spec(pg: &support::Pg, seeded: &support::Seeded, card: &str) {
    let stored = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "cards.spec_put",
            json!({
                "card_id": card,
                "story_persona": "a delivery team",
                "story_action": "the run to record the scenarios it executes",
                "story_benefit": "a step is evidence only for the scenario it carries",
                "feature": FEATURE,
                "dor": ready_dor(),
            }),
        ),
    )
    .await
    .expect("store the spec");
    assert_eq!(stored.status, 200, "{}", stored.body);
}

async fn create_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
    keys: Value,
) -> Result<InvokeOutcome, conveyor_actions::ActionError> {
    call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "runs.create",
            json!({ "card_id": card, "scenario_keys": keys }),
        ),
    )
    .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_key_is_refused() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let card = create_delivery_card(&pg, &seeded, &board, &active).await;
    put_spec(&pg, &seeded, &card).await;

    let refused = create_run(&pg, &seeded, &card, json!(["P9.9"]))
        .await
        .expect_err("an unknown scenario key refuses the run");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_scenario_unknown");

    // No run row was written: the refusal runs ahead of the INSERT.
    let card_id = Uuid::parse_str(&card).expect("the card id");
    let runs: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE card_id = $1")
        .bind(card_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the card's runs");
    assert_eq!(runs, 0, "a refused key writes no run");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn duplicate_keys_are_refused() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let card = create_delivery_card(&pg, &seeded, &board, &active).await;
    put_spec(&pg, &seeded, &card).await;

    // A plan names each scenario once: a repeated key is the action's typed 422, never the
    // database CHECK's 500.
    let refused = create_run(
        &pg,
        &seeded,
        &card,
        json!(["the-first-part", "the-first-part"]),
    )
    .await
    .expect_err("a repeated scenario key refuses the run");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_scenario_unknown");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn run_pins_the_spec_version() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let card = create_delivery_card(&pg, &seeded, &board, &active).await;
    put_spec(&pg, &seeded, &card).await;

    // Omitting the plan records an empty plan: a run certifies only the scenarios its creator
    // named, and the spec version is still pinned for the DoD binding.
    let created = create_run(&pg, &seeded, &card, Value::Null)
        .await
        .expect("a run with no explicit plan starts");
    assert_eq!(created.status, 201, "{}", created.body);
    let out = output(&created.body);
    assert_eq!(
        out["scenario_keys"],
        json!([]),
        "an unnamed plan is empty, never every scenario: {}",
        created.body
    );
    assert_eq!(out["work_package_spec_version"], 1, "{}", created.body);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_subset_plan_is_recorded() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let card = create_delivery_card(&pg, &seeded, &board, &active).await;
    put_spec(&pg, &seeded, &card).await;

    let created = create_run(&pg, &seeded, &card, json!(["the-second-part"]))
        .await
        .expect("a subset plan starts");
    assert_eq!(created.status, 201, "{}", created.body);
    assert_eq!(
        output(&created.body)["scenario_keys"],
        json!(["the-second-part"]),
        "{}",
        created.body
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn step_key_outside_the_plan_is_refused() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let card = create_delivery_card(&pg, &seeded, &board, &active).await;
    put_spec(&pg, &seeded, &card).await;
    let created = create_run(&pg, &seeded, &card, json!(["the-first-part"]))
        .await
        .expect("a one-scenario plan starts");
    assert_eq!(created.status, 201, "{}", created.body);
    let run_id = Uuid::parse_str(&text(output(&created.body), "id")).expect("the run id");

    let step = |keys: Vec<&str>| conveyor_store::workflow::run::NewWorkflowStep {
        position: 1,
        attempt: 1,
        node_id: Some("n1".to_owned()),
        action: "agent.run".to_owned(),
        input: json!({}),
        input_hash: None,
        scenario_keys: keys.into_iter().map(str::to_owned).collect(),
    };

    // A key outside the run's plan writes no step and answers the typed refusal.
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the transaction");
    let refused = conveyor_store::workflow::run::start_step_tx(
        &mut tx,
        seeded.tenant,
        run_id,
        &step(vec!["the-second-part"]),
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(conveyor_store::workflow::WorkflowStoreError::ScenarioKeyOutsidePlan { .. })
        ),
        "a key outside the plan is refused: {refused:?}"
    );
    tx.rollback().await.expect("roll back the refused step");

    // A key inside the plan is recorded on the step.
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the transaction");
    let step_id = conveyor_store::workflow::run::start_step_tx(
        &mut tx,
        seeded.tenant,
        run_id,
        &step(vec!["the-first-part"]),
    )
    .await
    .expect("a key inside the plan is recorded");
    tx.commit().await.expect("commit the step");
    let keys: Vec<String> = sqlx::query_scalar("SELECT scenario_keys FROM run_step WHERE id = $1")
        .bind(step_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the step's keys");
    assert_eq!(keys, vec!["the-first-part".to_owned()]);
}
