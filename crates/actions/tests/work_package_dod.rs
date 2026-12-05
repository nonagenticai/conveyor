//! The work-package Definition of Done binds to the run's pinned spec and to the `@verify`
//! citation (SPEC_V2 §5.8, D69; conveyor#1459, DG.1 and DG.5).
//!
//! A run records the spec version it started from. Editing the spec bumps the row's version in
//! place, so the old run's evidence is stale and the card cannot enter `done` against it. And
//! evidence may cite the scenario's `@verify` id as well as its name slug: the request-time
//! resolver maps the id to the key, and the projection matches either.
//!
//! `cargo test -p conveyor-actions --test work_package_dod`.

mod support;

use conveyor_actions::{
    ActionError, Authority, InvokeOutcome, InvokeRequest, Precondition, invoke, registry,
};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

const APP_KEY: &str = "conveyor-test";

fn request_with(
    actor: Uuid,
    action: &str,
    input: Value,
    precondition: Option<Precondition>,
) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some(format!("rid-dod-{}", Uuid::now_v7())),
        trace_id: Some("trace-dod".to_owned()),
        depth: 0,
        app_key: APP_KEY.to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    request_with(actor, action, input, None)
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

/// A delivery project, its board, and the `active` and `done` lanes.
async fn board_and_lanes(pg: &support::Pg, seeded: &support::Seeded) -> (String, String, String) {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "projects.create",
            json!({
                "title": format!("DoD {}", Uuid::now_v7().simple()),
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

async fn create_card_of_type(
    pg: &support::Pg,
    seeded: &support::Seeded,
    board: &str,
    lane: &str,
    card_type: &str,
) -> (String, i64) {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "cards.create",
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("DoD card {}", Uuid::now_v7().simple()),
                "card_type_code": card_type
            }),
        ),
    )
    .await
    .expect("create the card");
    assert_eq!(created.status, 201, "{}", created.body);
    let card = text(output(&created.body), "id");
    let version = output(&created.body)["version"].as_i64().unwrap_or(1);
    (card, version)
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

async fn put_spec(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
    feature: &str,
    precondition: Option<Precondition>,
) -> InvokeOutcome {
    call(
        pg,
        seeded,
        request_with(
            seeded.user_id,
            "cards.spec_put",
            json!({
                "card_id": card,
                "story_persona": "a delivery team",
                "story_action": "the work package to carry its acceptance",
                "story_benefit": "done is judged per scenario, not by a checkbox",
                "feature": feature,
                "dor": ready_dor(),
            }),
            precondition,
        ),
    )
    .await
    .expect("the spec write runs")
}

/// Create, start and finish a run with an explicit scenario plan; a completed attempt.
async fn run_to_success(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
    plan: &[&str],
) -> String {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "runs.create",
            json!({ "card_id": card, "scenario_keys": plan }),
        ),
    )
    .await
    .expect("create the run");
    assert_eq!(created.status, 201, "{}", created.body);
    assert_eq!(
        output(&created.body)["scenario_keys"],
        json!(plan),
        "the run records the named plan: {}",
        created.body
    );
    assert_eq!(
        output(&created.body)["work_package_spec_version"],
        1,
        "the run pins the spec version: {}",
        created.body
    );
    let run = text(output(&created.body), "id");
    let started = call(
        pg,
        seeded,
        request(seeded.user_id, "runs.start", json!({ "id": run })),
    )
    .await
    .expect("start the run");
    assert_eq!(started.status, 200, "{}", started.body);
    let finished = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "runs.finish",
            json!({ "id": run, "outcome": "succeeded" }),
        ),
    )
    .await
    .expect("finish the run");
    assert_eq!(finished.status, 200, "{}", finished.body);
    run
}

/// Open the card's `card_done` gate with per-scenario evidence through the real writer.
async fn request_scenario_gate(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
    scenario_evidence: Value,
) -> Result<InvokeOutcome, ActionError> {
    call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "approvals.request",
            json!({
                "card_id": card,
                "gate": "card_done",
                "kind": "card_dod",
                "require_evidence": true,
                "scenario_evidence": scenario_evidence,
            }),
        ),
    )
    .await
}

async fn approve(pg: &support::Pg, seeded: &support::Seeded, gate: &str) {
    let reviewer = support::reviewer_id(pg).await;
    let decided = call(
        pg,
        seeded,
        request(
            reviewer,
            "approvals.decide",
            json!({
                "approval_id": gate,
                "decision": "approve",
                "note": "the Definition of Done is met"
            }),
        ),
    )
    .await
    .expect("decide the gate");
    assert_eq!(decided.status, 200, "{}", decided.body);
}

async fn move_to_done(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
    version: i64,
    done: &str,
) -> Result<InvokeOutcome, ActionError> {
    call(
        pg,
        seeded,
        request_with(
            seeded.user_id,
            "cards.move",
            json!({ "id": card, "list_id": done }),
            Some(Precondition::Version(version)),
        ),
    )
    .await
}

const ONE_SCENARIO: &str = "Feature: the spec\n  @verify=P2-one\n  Scenario: one spec per card\n    Given a card\n    When the spec is written\n    Then one row exists\n";

const TWO_SCENARIOS: &str = "Feature: the work package\n\n  @verify=V1\n  Scenario: the first part\n    Given a work package\n    When the first part is executed\n    Then the first scenario passes\n\n  @verify=V2\n  Scenario: the second part\n    Given a work package\n    When the second part is executed\n    Then the second scenario passes\n";

const ONE_OF_TWO: &str = "Feature: the work package\n\n  @verify=V1\n  Scenario: the first part\n    Given a work package\n    When the first part is executed\n    Then the first scenario passes\n";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn done_uses_the_pinned_spec_version() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;

    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIOS, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["the-first-part", "the-second-part"]).await;

    // The gate is opened while the run's pinned version is current.
    let gate = request_scenario_gate(
        &pg,
        &seeded,
        &card,
        json!([
            {"scenario": "the-first-part", "run_id": run},
            {"scenario": "the-second-part", "run_id": run},
        ]),
    )
    .await
    .expect("the gate opens against the current spec");
    assert_eq!(gate.status, 200, "{}", gate.body);
    approve(&pg, &seeded, &text(output(&gate.body), "id")).await;

    // The spec is edited afterwards, removing the second scenario; the row's version bumps.
    let edited = put_spec(
        &pg,
        &seeded,
        &card,
        ONE_OF_TWO,
        Some(Precondition::Version(1)),
    )
    .await;
    assert_eq!(edited.status, 200, "{}", edited.body);
    let stored: i64 = sqlx::query_scalar(
        "SELECT version FROM work_package_spec WHERE tenant_id = $1 AND card_id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the spec version");
    assert_eq!(stored, 2, "the edit bumps the spec version in place");

    let refused = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect_err("evidence from the superseded spec version cannot close the edited DoD");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_verify_id_citation_verifies_the_scenario() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;

    let spec = put_spec(&pg, &seeded, &card, ONE_SCENARIO, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["one-spec-per-card"]).await;

    // The evidence cites the author's @verify id, not the scenario-name slug.
    let gate = request_scenario_gate(
        &pg,
        &seeded,
        &card,
        json!([{"scenario": "P2-one", "run_id": run}]),
    )
    .await
    .expect("the request-time resolver accepts the @verify id");
    assert_eq!(gate.status, 200, "{}", gate.body);
    approve(&pg, &seeded, &text(output(&gate.body), "id")).await;

    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("the verified scenario closes the DoD");
    assert_eq!(moved.status, 200, "{}", moved.body);
}
