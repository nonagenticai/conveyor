//! SPEC_V2 §5.8 (D69): a run records an **explicit** scenario plan (conveyor#1459, DG.2).
//!
//! Omitting `scenario_keys` records an empty plan — never "every scenario" — so an unnamed run
//! cannot verify any scenario by default; the caller names what it executes. A step may record
//! the keys it verified, but only inside its run's plan. The pinned spec version is still
//! written, because the DoD binds evidence to the version the run started from.
//!
//! `cargo test -p conveyor-actions --test work_package_dor`.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{ActionError, Authority, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

const APP_KEY: &str = "conveyor-test";

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some(format!("rid-dor-{}", Uuid::now_v7())),
        trace_id: Some("trace-dor".to_owned()),
        depth: 0,
        app_key: APP_KEY.to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    request: InvokeRequest,
) -> Result<InvokeOutcome, ActionError> {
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

async fn board_and_lanes(pg: &support::Pg, seeded: &support::Seeded) -> (String, String) {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "projects.create",
            json!({
                "title": format!("DoR {}", Uuid::now_v7().simple()),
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
    (board_id, lane("active"))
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

const TWO_SCENARIOS: &str = "Feature: the work package\n\n  @verify=V1\n  Scenario: the first part\n    Given a work package\n    When the first part is executed\n    Then the first scenario passes\n\n  @verify=V2\n  Scenario: the second part\n    Given a work package\n    When the second part is executed\n    Then the second scenario passes\n";

async fn delivery_card(pg: &support::Pg, seeded: &support::Seeded) -> String {
    seed_delivery_card_type(pg, seeded).await;
    let (board, active) = board_and_lanes(pg, seeded).await;
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "cards.create",
            json!({
                "board_id": board,
                "list_id": active,
                "name": format!("DoR card {}", Uuid::now_v7().simple()),
                "card_type_code": "delivery"
            }),
        ),
    )
    .await
    .expect("create the card");
    assert_eq!(created.status, 201, "{}", created.body);
    let card = text(output(&created.body), "id");
    let spec = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "cards.spec_put",
            json!({
                "card_id": card,
                "story_persona": "a delivery team",
                "story_action": "the work package to carry its acceptance",
                "story_benefit": "done is judged per scenario, not by a checkbox",
                "feature": TWO_SCENARIOS,
                "dor": ready_dor(),
            }),
        ),
    )
    .await
    .expect("the spec write runs");
    assert_eq!(spec.status, 200, "{}", spec.body);
    card
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unnamed_plan_does_not_default_to_every_scenario() {
    let (pg, seeded) = fixture().await;
    let card = delivery_card(&pg, &seeded).await;
    let card_id = Uuid::parse_str(&card).expect("the card id");

    // Omitting the plan records an empty plan; the spec version is still pinned.
    let created = call(
        &pg,
        &seeded,
        request(seeded.user_id, "runs.create", json!({ "card_id": card })),
    )
    .await
    .expect("the unnamed run starts");
    assert_eq!(created.status, 201, "{}", created.body);
    let run = text(output(&created.body), "id");
    assert_eq!(
        output(&created.body)["scenario_keys"],
        json!([]),
        "{}",
        created.body
    );
    assert_eq!(
        output(&created.body)["work_package_spec_version"],
        1,
        "{}",
        created.body
    );

    // Even a completed run with an empty plan verifies nothing: no key is carried.
    let run_id = Uuid::parse_str(&run).expect("the run id");
    sqlx::query("UPDATE run SET status = 'succeeded' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(run_id)
        .execute(&pg.super_pool)
        .await
        .expect("finish the run");
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the read");
    let verified = conveyor_store::work_package_spec::evidence_on_card_tx(
        &mut tx,
        seeded.tenant,
        card_id,
        "the-first-part",
        Some(run_id),
        None,
        None,
    )
    .await
    .expect("the evidence read");
    tx.commit().await.expect("commit the read");
    assert!(!verified, "an empty plan certifies no scenario");

    // An explicit plan is recorded, and a step records the key it verifies within that plan.
    let created = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "runs.create",
            json!({ "card_id": card, "scenario_keys": ["the-first-part"] }),
        ),
    )
    .await
    .expect("the explicit run starts");
    assert_eq!(created.status, 201, "{}", created.body);
    assert_eq!(
        output(&created.body)["scenario_keys"],
        json!(["the-first-part"]),
        "{}",
        created.body
    );
    let explicit = Uuid::parse_str(&text(output(&created.body), "id")).expect("the run id");
    sqlx::query("UPDATE run SET status = 'succeeded' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(explicit)
        .execute(&pg.super_pool)
        .await
        .expect("finish the explicit run");

    let step = conveyor_store::workflow::run::NewWorkflowStep {
        position: 1,
        attempt: 1,
        node_id: Some("n1".to_owned()),
        action: "agent.run".to_owned(),
        input: json!({}),
        input_hash: None,
        scenario_keys: vec!["the-first-part".to_owned()],
    };
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the step");
    let step_id =
        conveyor_store::workflow::run::start_step_tx(&mut tx, seeded.tenant, explicit, &step)
            .await
            .expect("a key inside the plan is recorded");
    tx.commit().await.expect("commit the step");
    sqlx::query("UPDATE run_step SET status = 'succeeded' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(step_id)
        .execute(&pg.super_pool)
        .await
        .expect("finish the step");

    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the read");
    let verified = conveyor_store::work_package_spec::evidence_on_card_tx(
        &mut tx,
        seeded.tenant,
        card_id,
        "the-first-part",
        None,
        Some(step_id),
        None,
    )
    .await
    .expect("the evidence read");
    tx.commit().await.expect("commit the read");
    assert!(verified, "the step records the key it verified");
}
