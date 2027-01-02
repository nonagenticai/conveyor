//! `cards.move` enforces the card type's Definition of Done (finding `v1-p54-1`).
//!
//! SPEC_V2 §5.4: the Definition of Done lives on `card_type.definition` and is checked before a
//! card enters a `done` list; an approval may override it with a reason. The gate is the product's
//! one approval primitive: an approved, card-scoped `card_done` gate carrying typed evidence or
//! the explicit `evidence_waiver` reason. A type that declares no acceptance has no gate.
//!
//! SPEC_V2 §5.8 (D69, #935) adds the work-package gates around the same `card_done` gate: a run
//! starts only from an INVEST-ready spec (`runs.create`), and a work package enters done only
//! when every parsed scenario has evidence naming it with a run or step of that card.
//!
//! `cargo test -p conveyor-actions --test card_done_gate`.

use crate::support;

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

/// The `feature` card type's Definition of Done, as the move reads it.
async fn set_dod(pg: &support::Pg, seeded: &support::Seeded, definition: Value) {
    sqlx::query("UPDATE card_type SET definition = $1 WHERE tenant_id = $2 AND code = 'feature'")
        .bind(definition)
        .bind(seeded.tenant.as_uuid())
        .execute(&pg.super_pool)
        .await
        .expect("set the feature Definition of Done");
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

async fn create_card(
    pg: &support::Pg,
    seeded: &support::Seeded,
    board: &str,
    lane: &str,
) -> (String, i64) {
    create_card_of_type(pg, seeded, board, lane, "feature").await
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

/// Open the card's `card_done` gate, optionally with a waiver reason.
async fn request_gate(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
    waiver: Option<&str>,
    require_evidence: bool,
) -> String {
    let mut input = json!({
        "card_id": card,
        "gate": "card_done",
        "kind": "card_dod",
        "require_evidence": require_evidence
    });
    if let Some(reason) = waiver {
        input["evidence_waiver_reason"] = json!(reason);
    }
    let requested = call(
        pg,
        seeded,
        request(seeded.user_id, "approvals.request", input),
    )
    .await
    .expect("open the Definition-of-Done gate");
    assert_eq!(requested.status, 200, "{}", requested.body);
    text(output(&requested.body), "id")
}

async fn approve(pg: &support::Pg, seeded: &support::Seeded, gate: &str) {
    // The work-package close chain requires laya accepted + an independent reviewer agent
    // before the human decision. Non-work-package feature cards keep the single human gate.
    let card_id: Option<Uuid> =
        sqlx::query_scalar("SELECT card_id FROM approval WHERE tenant_id = $1 AND id = $2::uuid")
            .bind(seeded.tenant_id)
            .bind(gate)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the gate's card");
    if let Some(card_id) = card_id {
        let card = card_id.to_string();
        if support::work_package::is_work_package(pg, seeded, &card).await {
            // A card without a stored spec has no basis to decide on.
            if support::work_package::card_done_digest(pg, seeded, gate)
                .await
                .is_some()
            {
                support::work_package::seed_laya_decision(pg, seeded, gate, "accepted").await;
            }
            support::work_package::approve_as_reviewer_agent(pg, seeded, gate).await;
        }
    }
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_card_with_a_definition_cannot_enter_done_without_its_gate() {
    let (pg, seeded) = fixture().await;
    set_dod(
        &pg,
        &seeded,
        json!({ "acceptance": ["DONE: the work is finished"] }),
    )
    .await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card(&pg, &seeded, &board, &active).await;

    let refused = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect_err("a card type with a Definition of Done must not enter done unproven");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "card_done_criteria_unmet");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approved_gate_with_a_waiver_permits_the_move() {
    let (pg, seeded) = fixture().await;
    set_dod(
        &pg,
        &seeded,
        json!({ "acceptance": ["DONE: the work is finished"] }),
    )
    .await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card(&pg, &seeded, &board, &active).await;
    let gate = request_gate(
        &pg,
        &seeded,
        &card,
        Some("the acceptance was verified by inspection"),
        true,
    )
    .await;
    approve(&pg, &seeded, &gate).await;

    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("an approved waiver permits the move");
    assert_eq!(moved.status, 200, "{}", moved.body);
    assert_eq!(output(&moved.body)["list_id"], done);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approved_gate_with_no_evidence_or_waiver_is_refused() {
    let (pg, seeded) = fixture().await;
    set_dod(
        &pg,
        &seeded,
        json!({ "acceptance": ["DONE: the work is finished"] }),
    )
    .await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card(&pg, &seeded, &board, &active).await;
    let gate = request_gate(&pg, &seeded, &card, None, false).await;
    approve(&pg, &seeded, &gate).await;

    let refused = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect_err("an empty Definition-of-Done gate proves nothing");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "card_done_evidence_missing");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_type_with_no_definition_moves_without_a_gate() {
    let (pg, seeded) = fixture().await;
    set_dod(&pg, &seeded, json!({})).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card(&pg, &seeded, &board, &active).await;

    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("a type with no acceptance has no gate to pass");
    assert_eq!(moved.status, 200, "{}", moved.body);
}

// ── SPEC_V2 §5.8 (D69): the work-package gates ─────────────────────────────────────────────

/// The two-scenario feature every work-package test authors. The scenario keys are
/// `the-first-part` and `the-second-part` — the stable ids evidence must name.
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

/// The six INVEST criteria, each met with evidence — an INVEST-ready definition of ready.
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

/// A structurally valid definition of ready with one criterion unmet: `cards.spec_put` stores
/// it, and the run-start gate is where the unmet criterion refuses.
fn unready_dor() -> Value {
    let mut dor = ready_dor();
    dor["small"] = json!({"met": false, "evidence": "two runs are planned"});
    dor
}

/// A `delivery` card type and the matrix row that lets it move `active → done`.
///
/// The dev catalogue seeds only `feature`/`bug`; both §5.8's scope predicate and the lane matrix
/// key on the card type's code, so the fixture owns both. The cache clear is the board fixture's
/// rule for a catalogue row written after a possible earlier read in this process.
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

/// Author the card's work-package spec through the real writer, `cards.spec_put`.
async fn put_spec(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
    dor: Value,
) -> Result<InvokeOutcome, ActionError> {
    call(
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
                "feature": FEATURE,
                "dor": dor,
            }),
        ),
    )
    .await
}

/// Start the card's run through `runs.create`, naming the whole plan explicitly on a work
/// package, and finish it as a succeeded attempt: the DoD accepts only evidence from a
/// completed run pinned to the current spec version. A plain card has no plan to name.
async fn create_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
) -> Result<InvokeOutcome, ActionError> {
    let card_id = Uuid::parse_str(card).expect("the card id");
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the fixture read");
    let work_package =
        conveyor_store::work_package_spec::is_work_package_card_tx(&mut tx, seeded.tenant, card_id)
            .await
            .expect("the scope predicate");
    tx.commit().await.expect("commit the fixture read");

    let input = if work_package {
        json!({
            "card_id": card,
            "scenario_keys": ["the-first-part", "the-second-part"]
        })
    } else {
        json!({ "card_id": card })
    };
    let created = call(pg, seeded, request(seeded.user_id, "runs.create", input)).await?;
    if created.status == 201 {
        let run = text(output(&created.body), "id");
        sqlx::query("UPDATE run SET status = 'succeeded' WHERE tenant_id = $1 AND id = $2::uuid")
            .bind(seeded.tenant_id)
            .bind(&run)
            .execute(&pg.super_pool)
            .await
            .expect("finish the fixture run");
    }
    Ok(created)
}

/// Read the card's work-package spec (with its derived DoD) through `cards.spec_get`.
async fn get_spec(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
) -> Result<InvokeOutcome, ActionError> {
    call(
        pg,
        seeded,
        request(seeded.user_id, "cards.spec_get", json!({ "card_id": card })),
    )
    .await
}

/// The DoD rows' `verified` flags by scenario key, as `cards.spec_get` returns them.
fn dod_verified(body: &Value) -> std::collections::BTreeMap<String, bool> {
    output(body)["dod"]
        .as_array()
        .expect("the DoD rows")
        .iter()
        .map(|row| {
            (
                text(row, "scenario"),
                row["verified"].as_bool().expect("a verified flag"),
            )
        })
        .collect()
}

/// Record an approved `card_done` gate whose `meta` is exactly `meta`.
///
/// `approvals.request` now writes per-scenario evidence through `scenario_evidence` (see
/// [`request_scenario_gate`]); this fixture stays for the `meta` shapes the product writer must
/// refuse — a foreign card's run, a numeric id, a waiver-only row — which the gate still has to
/// judge when a stored row carries them.
async fn approve_gate(pg: &support::Pg, seeded: &support::Seeded, card: &str, meta: Value) {
    let card_id = Uuid::parse_str(card).expect("the card id");
    let approval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, card_id, gate, kind, status, meta)
         VALUES ($1, $2, 'card_done', 'card_dod', 'approved', $3)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(card_id)
    .bind(meta)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the approved card_done gate");
    if support::work_package::is_work_package(pg, seeded, card).await {
        let gate_id = approval_id.to_string();
        // A card without a stored spec has no basis to decide on.
        if support::work_package::card_done_digest(pg, seeded, &gate_id)
            .await
            .is_some()
        {
            support::work_package::seed_laya_decision(pg, seeded, &gate_id, "accepted").await;
        }
        let agent = support::work_package::reviewer_agent_id(pg, seeded).await;
        let human = support::reviewer_id(pg).await;
        for (approver, kind) in [(agent, "agent"), (human, "human")] {
            sqlx::query(
                "INSERT INTO approval_decision
                     (tenant_id, approval_id, approver_id, decision, note, decided_by_kind)
                 VALUES ($1, $2, $3, 'approve', 'fixture close', $4)",
            )
            .bind(seeded.tenant_id)
            .bind(approval_id)
            .bind(approver)
            .bind(kind)
            .execute(&pg.super_pool)
            .await
            .expect("the fixture approval decision");
        }
    }
}

/// One `run_step` on the run, returned as the id scenario evidence can cite.
async fn record_run_step(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    scenario: &str,
) -> String {
    record_run_step_at(pg, seeded, run, 1, 1, &[scenario]).await
}

/// One `run_step` at a position and attempt, carrying the §5.8 keys it verifies.
async fn record_run_step_at(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    position: i32,
    attempt: i32,
    scenario: &[&str],
) -> String {
    let run_id = Uuid::parse_str(run).expect("the run id");
    let keys: Vec<String> = scenario.iter().map(|key| (*key).to_owned()).collect();
    let step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, attempt, action, status, scenario_keys)
         VALUES ($1, $2, $3, $4, 'agent.run', 'succeeded', $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(run_id)
    .bind(position)
    .bind(attempt)
    .bind(&keys)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the run's step");
    step.to_string()
}

/// One executed step for `scenario`: a scenario executor's step whose runner attempt succeeded.
async fn record_executed_step(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
    run: &str,
    scenario: &str,
) -> String {
    support::work_package::record_runner_step(pg, seeded, card, run, scenario)
        .await
        .to_string()
}

/// How many `card_done` gates the card has.
async fn card_done_gates(pg: &support::Pg, seeded: &support::Seeded, card: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM approval
          WHERE tenant_id = $1 AND card_id = $2 AND gate = 'card_done'",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(card).expect("the card id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the card's gates")
}

/// Open a `card_done` gate with per-scenario evidence through the real product writer.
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_on_a_work_package_with_no_spec_is_refused() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;

    let refused = create_run(&pg, &seeded, &card)
        .await
        .expect_err("a work package with no spec is not ready to start");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_dor_unmet");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_on_a_work_package_with_an_unmet_invest_criterion_is_refused() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;

    // The spec is stored — readiness is the run-start gate's refusal, not the writer's.
    let stored = put_spec(&pg, &seeded, &card, unready_dor())
        .await
        .expect("a structurally valid spec is stored");
    assert_eq!(stored.status, 200, "{}", stored.body);

    let refused = create_run(&pg, &seeded, &card)
        .await
        .expect_err("an unmet INVEST criterion refuses the start");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_dor_unmet");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_on_a_ready_work_package_is_created() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;

    let stored = put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("an INVEST-ready spec is stored");
    assert_eq!(stored.status, 200, "{}", stored.body);

    let created = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(created.status, 201, "{}", created.body);
    assert!(
        !text(output(&created.body), "id").is_empty(),
        "the run has an id: {}",
        created.body
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_work_package_with_one_uncovered_scenario_cannot_enter_done() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");

    // Only the first scenario is evidenced; the second is uncovered.
    approve_gate(
        &pg,
        &seeded,
        &card,
        json!({"evidence": [{"scenario": "the-first-part", "run_id": run_id}]}),
    )
    .await;

    let refused = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect_err("every scenario needs its own evidence before done");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains("the-second-part"),
        "the refusal names the uncovered scenario: {}",
        refused.detail
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_work_package_with_every_scenario_evidenced_enters_done() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    record_executed_step(&pg, &seeded, &card, &run_id, "the-first-part").await;
    let step_id = record_executed_step(&pg, &seeded, &card, &run_id, "the-second-part").await;

    // The first scenario cites the run that executed it, the second a step of it; the second key
    // arrives in `scenario_id`: both accepted spellings and both ownership paths.
    approve_gate(
        &pg,
        &seeded,
        &card,
        json!({"evidence": [
            {"scenario": "the-first-part", "run_id": run_id},
            {"scenario_id": "the-second-part", "step_id": step_id},
        ]}),
    )
    .await;

    // Every scenario is verified by this card's own run and step — the read model and the gate
    // read the same rows, so `cards.spec_get` reports both verified before the move.
    let spec = get_spec(&pg, &seeded, &card).await.expect("read the spec");
    assert_eq!(spec.status, 200, "{}", spec.body);
    let verified = dod_verified(&spec.body);
    assert_eq!(verified.get("the-first-part"), Some(&true), "{spec:?}");
    assert_eq!(verified.get("the-second-part"), Some(&true), "{spec:?}");
    // An evidenced gate records no waiver, so the field is absent rather than null.
    assert!(
        output(&spec.body).get("evidence_waiver").is_none(),
        "no waiver was recorded: {}",
        spec.body
    );

    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("every scenario is evidenced by this card's run");
    assert_eq!(moved.status, 200, "{}", moved.body);
    assert_eq!(output(&moved.body)["list_id"], done);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn step_scoped_evidence() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    // The step verifies nothing: it carries no §5.8 key.
    let step_id = record_run_step_at(&pg, &seeded, &run_id, 1, 1, &[]).await;

    approve_gate(
        &pg,
        &seeded,
        &card,
        json!({"evidence": [
            {"scenario": "the-first-part", "step_id": step_id},
            {"scenario": "the-second-part", "run_id": run_id},
        ]}),
    )
    .await;

    let spec = get_spec(&pg, &seeded, &card).await.expect("read the spec");
    assert_eq!(spec.status, 200, "{}", spec.body);
    let verified = dod_verified(&spec.body);
    assert_eq!(verified.get("the-first-part"), Some(&false), "{spec:?}");
    assert_eq!(verified.get("the-second-part"), Some(&true), "{spec:?}");

    let refused = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect_err("a step that carries no key verifies nothing");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains("the-first-part"),
        "the refusal names the unverified scenario: {}",
        refused.detail
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn retry_attempt_binds_the_step_row() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    // The first attempt failed without verifying anything; the retry carries the key. The
    // evidence cites the retry's own row — an attempt is the row, never a position.
    record_run_step_at(&pg, &seeded, &run_id, 1, 1, &[]).await;
    let retry = record_run_step_at(&pg, &seeded, &run_id, 1, 2, &["the-first-part"]).await;

    approve_gate(
        &pg,
        &seeded,
        &card,
        json!({"evidence": [
            {"scenario": "the-first-part", "step_id": retry},
            {"scenario": "the-second-part", "run_id": run_id},
        ]}),
    )
    .await;

    let spec = get_spec(&pg, &seeded, &card).await.expect("read the spec");
    assert_eq!(spec.status, 200, "{}", spec.body);
    let verified = dod_verified(&spec.body);
    assert_eq!(verified.get("the-first-part"), Some(&true), "{spec:?}");
    assert_eq!(verified.get("the-second-part"), Some(&true), "{spec:?}");

    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("the retry's row is the evidence");
    assert_eq!(moved.status, 200, "{}", moved.body);
    assert_eq!(output(&moved.body)["list_id"], done);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_attempt_is_not_evidence_for_the_retry() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    // The first attempt failed without verifying anything, and the retry carries the key. A
    // citation of the failed attempt's row is not evidence for the scenario: the keys live on
    // the row that actually verified it, never on the position.
    let failed = record_run_step_at(&pg, &seeded, &run_id, 1, 1, &[]).await;
    record_run_step_at(&pg, &seeded, &run_id, 1, 2, &["the-first-part"]).await;

    approve_gate(
        &pg,
        &seeded,
        &card,
        json!({"evidence": [
            {"scenario": "the-first-part", "step_id": failed},
            {"scenario": "the-second-part", "run_id": run_id},
        ]}),
    )
    .await;

    let spec = get_spec(&pg, &seeded, &card).await.expect("read the spec");
    assert_eq!(spec.status, 200, "{}", spec.body);
    let verified = dod_verified(&spec.body);
    assert_eq!(verified.get("the-first-part"), Some(&false), "{spec:?}");
    assert_eq!(verified.get("the-second-part"), Some(&true), "{spec:?}");

    let refused = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect_err("the failed attempt's row verifies nothing");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_scenario_evidenced_by_another_cards_run_reads_unverified_and_is_refused() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");

    // A run of a *different* card in the same tenant: a real run, but not this work package's.
    let (other, _other_version) = create_card(&pg, &seeded, &board, &active).await;
    let other_run = create_run(&pg, &seeded, &other)
        .await
        .expect("a plain card starts a run");
    assert_eq!(other_run.status, 201, "{}", other_run.body);
    let other_run_id = text(output(&other_run.body), "id");

    // The gate cites the foreign run for the first scenario; the second names nothing.
    approve_gate(
        &pg,
        &seeded,
        &card,
        json!({"evidence": [
            {"scenario": "the-first-part", "run_id": other_run_id},
        ]}),
    )
    .await;

    // The read model is the gate's projection: neither row is verified by another card's run.
    let spec = get_spec(&pg, &seeded, &card).await.expect("read the spec");
    assert_eq!(spec.status, 200, "{}", spec.body);
    let verified = dod_verified(&spec.body);
    assert_eq!(verified.get("the-first-part"), Some(&false), "{spec:?}");
    assert_eq!(verified.get("the-second-part"), Some(&false), "{spec:?}");

    let refused = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect_err("another card's run never verifies this card's scenario");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains("the-first-part"),
        "the refusal names the unverified scenario: {}",
        refused.detail
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_numeric_run_id_is_never_evidence() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");

    // The first scenario cites a number (the domain's lax rule would accept it); the second
    // cites this card's own run, so only the second row can be verified.
    approve_gate(
        &pg,
        &seeded,
        &card,
        json!({"evidence": [
            {"scenario": "the-first-part", "run_id": 42},
            {"scenario_id": "the-second-part", "run_id": run_id},
        ]}),
    )
    .await;

    let spec = get_spec(&pg, &seeded, &card).await.expect("read the spec");
    assert_eq!(spec.status, 200, "{}", spec.body);
    let verified = dod_verified(&spec.body);
    assert_eq!(verified.get("the-first-part"), Some(&false), "{spec:?}");
    assert_eq!(verified.get("the-second-part"), Some(&true), "{spec:?}");

    let refused = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect_err("a numeric id cannot name a run");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains("the-first-part"),
        "the refusal names the numeric-id scenario: {}",
        refused.detail
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_non_delivery_card_is_not_a_work_package() {
    let (pg, seeded) = fixture().await;
    // The delivery card type is absent from this tenant: a `feature` card cannot be one.
    set_dod(
        &pg,
        &seeded,
        json!({ "acceptance": ["DONE: the work is finished"] }),
    )
    .await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card(&pg, &seeded, &board, &active).await;

    // Non-scenario evidence satisfies the type-level floor; no spec is owed.
    approve_gate(
        &pg,
        &seeded,
        &card,
        json!({"evidence": [{"kind": "governed_asset", "id": "an-approved-asset"}]}),
    )
    .await;

    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("a feature card keeps the type-level DoD only");
    assert_eq!(moved.status, 200, "{}", moved.body);
}

/// A spec'd card's `card_done` still opens when the caller names typed evidence. §5.8 derives
/// evidence only for a request that names none at all; before the fix the derivation ran anyway
/// and refused an unverified spec with 422 even though the caller had supplied evidence.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn typed_evidence_still_opens_a_specs_card_done() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("the spec is authored");

    // With nothing named, the derivation is the only evidence source and the unverified spec
    // refuses the close — this is the path P3 owns.
    let refused = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "approvals.request",
            json!({"card_id": card, "gate": "card_done", "kind": "card_dod"}),
        ),
    )
    .await
    .expect_err("an unverified spec has no derived evidence");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");

    // Typed evidence is evidence: the derivation must not run and overrule it. The typed list
    // resolves against a real approved asset, as `approvals.request` requires.
    let asset: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title, status)
         VALUES ($1, 'requirement', 'EVID-TYPED-DONE', 'The typed close evidence', 'approved')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the approved governed asset");
    let requested = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "approvals.request",
            json!({
                "card_id": card,
                "gate": "card_done",
                "kind": "card_dod",
                "evidence": [{"kind": "governed_asset", "id": asset}],
            }),
        ),
    )
    .await
    .expect("typed evidence opens the gate");
    assert_eq!(requested.status, 200, "{}", requested.body);
}

/// §5.8's derivation is the work package's rule: a card that merely holds a spec is not closed
/// per scenario, so a request naming no evidence opens rather than being refused against
/// scenarios the done move never reads.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_non_work_package_cards_spec_is_not_derived() {
    let (pg, seeded) = fixture().await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card(&pg, &seeded, &board, &active).await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("the spec is stored");

    let requested = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "approvals.request",
            json!({"card_id": card, "gate": "card_done", "kind": "card_dod"}),
        ),
    )
    .await
    .expect("no derivation applies to a non-work-package card");
    assert_eq!(requested.status, 200, "{}", requested.body);
}

/// A `Rule:`-scoped Background is the same hole one grammar level down: gherkin keeps it on
/// the rule and the validator flattens a rule's scenarios into the spec, so its steps would be
/// dropped. The spec writer refuses it, and card mode therefore never sees it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rule_scoped_background_is_refused_by_the_spec_writer() {
    let (pg, seeded) = fixture().await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card(&pg, &seeded, &board, &active).await;

    let refused = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "cards.spec_put",
            json!({
                "card_id": card,
                "story_persona": "a delivery team",
                "story_action": "the work package to carry its acceptance",
                "story_benefit": "done is judged per scenario, not by a checkbox",
                "feature": "Feature: a rule background\n  Rule: a rule\n    Background:\n      Given a shared precondition\n    @verify=P2-rb\n    Scenario: one scenario\n      Given a card\n      When the spec is written\n      Then one row exists\n",
                "dor": ready_dor(),
            }),
        ),
    )
    .await
    .expect_err("a rule-scoped Background cannot run");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(
        refused.code, "work_package_scenarios_missing",
        "{}",
        refused.detail
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_waiver_does_not_excuse_a_missing_spec() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    approve_gate(
        &pg,
        &seeded,
        &card,
        json!({"evidence_waiver": "the acceptance was verified by inspection"}),
    )
    .await;

    let refused = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect_err("a waiver excuses evidence, never the spec");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains("no spec"),
        "the refusal names the missing spec: {}",
        refused.detail
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_waiver_moves_a_work_package_with_a_spec_to_done() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    approve_gate(
        &pg,
        &seeded,
        &card,
        json!({"evidence_waiver": "the acceptance was verified by inspection"}),
    )
    .await;

    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("a non-empty waiver excuses the per-scenario evidence");
    assert_eq!(moved.status, 200, "{}", moved.body);
    assert_eq!(output(&moved.body)["list_id"], done);
}

/// The waiver is part of the read model, not only of the gate: a waived `card_done` gate lets
/// the move pass with every DoD row unverified, and `cards.spec_get` must name the recorded
/// reason so a reader can tell why it passed. The rows stay as they are — the evidence is
/// genuinely absent — and the read agrees with the gate's pass.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_waived_spec_reads_the_recorded_waiver_and_moves() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let reason = "the acceptance was verified by inspection";
    approve_gate(&pg, &seeded, &card, json!({ "evidence_waiver": reason })).await;

    let spec = get_spec(&pg, &seeded, &card).await.expect("read the spec");
    assert_eq!(spec.status, 200, "{}", spec.body);
    assert_eq!(
        output(&spec.body)["evidence_waiver"],
        reason,
        "{}",
        spec.body
    );
    assert!(
        dod_verified(&spec.body).values().all(|verified| !*verified),
        "a waiver excuses evidence; the DoD rows stay unverified: {}",
        spec.body
    );

    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("the recorded waiver opens the done gate");
    assert_eq!(moved.status, 200, "{}", moved.body);
    assert_eq!(output(&moved.body)["list_id"], done);
}

/// Approving judges the evidence a gate cites again, and a waived gate cites none: it is approved
/// through the close chain and opens the move, with every DoD row still unverified.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_waived_work_package_gate_is_approved_through_the_decision() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let reason = "the acceptance was verified by inspection";
    let gate = request_gate(&pg, &seeded, &card, Some(reason), true).await;
    approve(&pg, &seeded, &gate).await;

    let status: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2::uuid")
            .bind(seeded.tenant_id)
            .bind(&gate)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the gate's status");
    assert_eq!(status, "approved");
    let spec = get_spec(&pg, &seeded, &card).await.expect("read the spec");
    assert_eq!(output(&spec.body)["evidence_waiver"], reason);
    assert!(
        dod_verified(&spec.body).values().all(|verified| !*verified),
        "a waiver verifies nothing: {}",
        spec.body
    );
    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("the approved waiver opens the done gate");
    assert_eq!(moved.status, 200, "{}", moved.body);
}

// ── The product writer for per-scenario evidence, and the read / birth guards ──────────────

/// §5.8's evidence now has a product writer: `approvals.request` accepts `scenario_evidence`,
/// validates the run/step is the gated card's, stores the done gate's own shape in
/// `meta.evidence`, and that stored gate is what lets the card enter done.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scenario_evidence_written_through_approvals_request_permits_done() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    record_executed_step(&pg, &seeded, &card, &run_id, "the-first-part").await;
    let step_id = record_executed_step(&pg, &seeded, &card, &run_id, "the-second-part").await;

    let requested = request_scenario_gate(
        &pg,
        &seeded,
        &card,
        json!([
            {"scenario": "the-first-part", "run_id": run_id},
            {"scenario": "the-second-part", "step_id": step_id},
        ]),
    )
    .await
    .expect("the product writer accepts per-scenario evidence");
    assert_eq!(requested.status, 200, "{}", requested.body);
    let stored = output(&requested.body)["evidence"]
        .as_array()
        .expect("the gate's stored evidence");
    assert_eq!(stored.len(), 2, "{}", requested.body);
    assert_eq!(stored[0]["scenario"], "the-first-part");
    assert_eq!(stored[0]["run_id"], run_id);
    assert_eq!(stored[1]["scenario"], "the-second-part");
    assert_eq!(stored[1]["step_id"], step_id);

    let gate = text(output(&requested.body), "id");
    approve(&pg, &seeded, &gate).await;
    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("the done gate accepts the evidence the product writer stored");
    assert_eq!(moved.status, 200, "{}", moved.body);
    assert_eq!(output(&moved.body)["list_id"], done);
}

/// The writer refuses another card's run where the defect is introduced — at request time, naming
/// the scenario — instead of storing a gate the `done` move would later reject.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scenario_evidence_naming_another_cards_run_is_refused_at_request_time() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    // The gate card owns a spec, so the citation resolves to one of its scenarios; the refusal
    // below is then the ownership of the run, which is this test's subject.
    let spec = put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("the spec write");
    assert_eq!(spec.status, 200, "{}", spec.body);

    let (other, _other_version) = create_card(&pg, &seeded, &board, &active).await;
    let other_run = create_run(&pg, &seeded, &other)
        .await
        .expect("a plain card starts a run");
    assert_eq!(other_run.status, 201, "{}", other_run.body);
    let other_run_id = text(output(&other_run.body), "id");

    let refused = request_scenario_gate(
        &pg,
        &seeded,
        &card,
        json!([{"scenario": "the-first-part", "run_id": other_run_id}]),
    )
    .await
    .expect_err("another card's run never evidences this card's scenario");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "gate_evidence_not_live");
    assert!(
        refused.detail.contains("the-first-part"),
        "the refusal names the scenario: {}",
        refused.detail
    );

    let gates: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval
          WHERE tenant_id = $1 AND card_id = $2 AND gate = 'card_done'",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card).expect("the card id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the card's gates");
    assert_eq!(gates, 0, "a refused request writes no gate row");
}

/// A succeeded run that lists the scenarios but has no steps did nothing, so it proves nothing
/// (owner ruling 2026-12-30; conveyor#4591).
// @verify=DI-4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_that_executed_nothing_is_not_evidence() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");

    let cited = json!([
        {"scenario": "the-first-part", "run_id": run_id},
        {"scenario": "the-second-part", "run_id": run_id},
    ]);
    let refused = request_scenario_gate(&pg, &seeded, &card, cited)
        .await
        .expect_err("a run with no steps is not evidence");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "gate_evidence_run_not_executed");
    assert!(
        refused.detail.contains("the-first-part") && refused.detail.contains("no succeeded step"),
        "the refusal names the scenario and what is missing: {}",
        refused.detail
    );
    assert_eq!(card_done_gates(&pg, &seeded, &card).await, 0);

    let spec = get_spec(&pg, &seeded, &card).await.expect("read the spec");
    assert_eq!(
        dod_verified(&spec.body),
        std::collections::BTreeMap::from([
            ("the-first-part".to_owned(), false),
            ("the-second-part".to_owned(), false),
        ]),
        "every scenario stays unproven"
    );
    let blocked = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect_err("done is refused without the gate");
    assert_eq!(blocked.status, 409, "{}", blocked.detail);
    assert_eq!(blocked.code, "card_done_criteria_unmet");
}

/// Steps that ran another scenario, failed, or only repeat the plan do not execute the cited one.
// @verify=RUNEXEC.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_without_an_executed_step_for_the_scenario_is_refused() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    let cited = json!([{"scenario": "the-first-part", "run_id": run_id}]);

    // An executed step for the other scenario, then an agent step that declares this one.
    record_executed_step(&pg, &seeded, &card, &run_id, "the-second-part").await;
    support::work_package::record_step(
        &pg,
        &seeded,
        &run_id,
        "the-first-part",
        "agent.run",
        json!({"body": "done"}),
    )
    .await;
    // A failed attempt at this scenario, which the other scenario's success must not hide.
    sqlx::query(
        "INSERT INTO run_step (tenant_id, run_id, position, attempt, action, status, scenario_keys,
                               started_at, finished_at)
         VALUES ($1, $2::uuid, 3, 1, 'media.run_gherkin', 'failed', ARRAY['the-first-part'],
                 now(), now())",
    )
    .bind(seeded.tenant_id)
    .bind(&run_id)
    .execute(&pg.super_pool)
    .await
    .expect("the failed attempt");

    let refused = request_scenario_gate(&pg, &seeded, &card, cited.clone())
        .await
        .expect_err("no step executed the cited scenario");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "gate_evidence_run_not_executed");
    assert_eq!(card_done_gates(&pg, &seeded, &card).await, 0);

    // One executed step for the scenario is the only thing that was missing.
    record_executed_step(&pg, &seeded, &card, &run_id, "the-first-part").await;
    let requested = request_scenario_gate(&pg, &seeded, &card, cited)
        .await
        .expect("the run now executed the scenario");
    assert_eq!(requested.status, 200, "{}", requested.body);
}

// @verify=RUNEXEC.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_with_an_executed_step_for_the_scenario_closes_the_card() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    record_executed_step(&pg, &seeded, &card, &run_id, "the-first-part").await;
    record_executed_step(&pg, &seeded, &card, &run_id, "the-second-part").await;

    let cited = json!([
        {"scenario": "the-first-part", "run_id": run_id},
        {"scenario": "the-second-part", "run_id": run_id},
    ]);
    let requested = request_scenario_gate(&pg, &seeded, &card, cited)
        .await
        .expect("the run executed both scenarios");
    assert_eq!(requested.status, 200, "{}", requested.body);
    approve(&pg, &seeded, &text(output(&requested.body), "id")).await;

    let spec = get_spec(&pg, &seeded, &card).await.expect("read the spec");
    assert!(
        dod_verified(&spec.body).values().all(|verified| *verified),
        "every scenario is verified: {}",
        spec.body
    );
    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("an executed run closes the card");
    assert_eq!(moved.status, 200, "{}", moved.body);
    assert_eq!(output(&moved.body)["list_id"], done);
}

/// The rule judges requests and approvals. A gate approved before it keeps its meaning.
// @verify=RUNEXEC.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_already_approved_gate_citing_a_stepless_run_still_closes() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    approve_gate(
        &pg,
        &seeded,
        &card,
        json!({"evidence": [
            {"scenario": "the-first-part", "run_id": run_id},
            {"scenario": "the-second-part", "run_id": run_id},
        ]}),
    )
    .await;

    let spec = get_spec(&pg, &seeded, &card).await.expect("read the spec");
    assert!(
        dod_verified(&spec.body).values().all(|verified| *verified),
        "a stored gate is not re-judged: {}",
        spec.body
    );
    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("the approved gate still opens the done lane");
    assert_eq!(moved.status, 200, "{}", moved.body);
}

/// A run whose only step is an agent step that names no scenario, as recorded live with 0 ms, is
/// not evidence although the run itself lists the scenario.
// @verify=RUNEXEC.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lone_agent_step_without_the_scenario_key_is_refused() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    sqlx::query(
        "INSERT INTO run_step (tenant_id, run_id, position, attempt, action, status, scenario_keys,
                               started_at, finished_at, duration_ms)
         VALUES ($1, $2::uuid, 1, 1, 'agent.run', 'succeeded', '{}', now(), now(), 0)",
    )
    .bind(seeded.tenant_id)
    .bind(&run_id)
    .execute(&pg.super_pool)
    .await
    .expect("the lone agent step");

    let cited = json!([{"scenario": "the-first-part", "run_id": run_id}]);
    let refused = request_scenario_gate(&pg, &seeded, &card, cited)
        .await
        .expect_err("an agent step that names no scenario executed none");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "gate_evidence_run_not_executed");
    assert_eq!(card_done_gates(&pg, &seeded, &card).await, 0);
}

/// A step that ran something else and only declares the scenario key is not evidence, whether the
/// request cites the step or its run. A workflow's control-flow and gate nodes are such steps
/// too, and so is a process gate, which records an empty action.
// @verify=RUNEXEC.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unrelated_action_step_that_declares_the_scenario_is_refused() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    for action in ["cards.get", "condition", "loop", "gate", ""] {
        let unrelated = support::work_package::record_step(
            &pg,
            &seeded,
            &run_id,
            "the-first-part",
            action,
            json!({"ok": true}),
        )
        .await;
        for (cited, code) in [
            (
                json!([{"scenario": "the-first-part", "step_id": unrelated}]),
                "gate_evidence_step_not_executed",
            ),
            (
                json!([{"scenario": "the-first-part", "run_id": run_id}]),
                "gate_evidence_run_not_executed",
            ),
        ] {
            let refused = request_scenario_gate(&pg, &seeded, &card, cited)
                .await
                .expect_err("declaring the key is not executing the scenario");
            assert_eq!(refused.status, 422, "{action}: {}", refused.detail);
            assert_eq!(refused.code, code, "{action}: {}", refused.detail);
            assert!(
                refused.detail.contains("media.run_gherkin"),
                "the refusal says what would count: {}",
                refused.detail
            );
        }
    }
    assert_eq!(card_done_gates(&pg, &seeded, &card).await, 0);
}

/// The step's own keys must carry the scenario key. A step that executed another scenario and a
/// step recorded only under the `@verify` id prove nothing, although the run's plan, which the
/// caller declares in `runs.create`, lists the scenario. A malformed id cites nothing.
// @verify=RUNEXEC.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_a_step_that_carries_the_scenario_key_is_evidence() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    let other = record_executed_step(&pg, &seeded, &card, &run_id, "the-second-part").await;
    let step = record_executed_step(&pg, &seeded, &card, &run_id, "the-first-part").await;
    let set_keys = async |keys: &[&str]| {
        let keys: Vec<String> = keys.iter().map(|key| (*key).to_owned()).collect();
        sqlx::query("UPDATE run_step SET scenario_keys = $3 WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&step).expect("the step id"))
            .bind(keys)
            .execute(&pg.super_pool)
            .await
            .expect("rewrite the step's keys");
    };

    // The step ran the first part, but its row names only the `@verify` id.
    set_keys(&["V1"]).await;
    for scenario in ["the-first-part", "V1"] {
        for (cited, code) in [
            (
                json!({"scenario": scenario, "step_id": step}),
                "gate_evidence_not_live",
            ),
            (
                json!({"scenario": scenario, "step_id": other}),
                "gate_evidence_not_live",
            ),
            (
                json!({"scenario": scenario, "run_id": run_id}),
                "gate_evidence_run_not_executed",
            ),
        ] {
            let refused = request_scenario_gate(&pg, &seeded, &card, json!([cited]))
                .await
                .expect_err("no step carries the scenario key");
            assert_eq!(refused.status, 422, "{cited}: {}", refused.detail);
            assert_eq!(refused.code, code, "{cited}: {}", refused.detail);
        }
    }
    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("the derivation needs the key as well");
    assert_eq!(refused.code, "work_package_evidence_unmet");

    // An id that is not a UUID names no row.
    for id in [json!(7), json!("7"), json!("run-1")] {
        for field in ["run_id", "step_id"] {
            let mut cited = json!({"scenario": "the-first-part"});
            cited[field] = id.clone();
            let refused = request_scenario_gate(&pg, &seeded, &card, json!([cited]))
                .await
                .expect_err("a malformed id is refused");
            assert!(
                (400..500).contains(&refused.status),
                "{field} {id}: {} {}",
                refused.status,
                refused.detail
            );
        }
    }
    assert_eq!(card_done_gates(&pg, &seeded, &card).await, 0);

    // With the key on the step, the request may name the scenario by its `@verify` id.
    set_keys(&["the-first-part"]).await;
    let cited = json!([{"scenario": "V1", "step_id": step}]);
    let requested = request_scenario_gate(&pg, &seeded, &card, cited)
        .await
        .expect("the step carries the key and executed the scenario");
    assert_eq!(requested.status, 200, "{}", requested.body);
}

/// Per-scenario evidence is anchored to a card: a run-scoped request without `card_id` is a
/// schema-level refusal, because a run alone does not name whose scenario it proves.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scenario_evidence_requires_the_gate_card() {
    let (pg, seeded) = fixture().await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card(&pg, &seeded, &board, &active).await;
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a plain card starts a run");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");

    let refused = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "approvals.request",
            json!({
                "run_id": run_id,
                "gate": "card_done",
                "kind": "card_dod",
                "scenario_evidence": [
                    {"scenario": "the-first-part", "run_id": run_id},
                ],
            }),
        ),
    )
    .await
    .expect_err("scenario evidence without a card has no subject");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "action-invalid-input");
    assert_eq!(refused.errors[0].field, "card_id", "{:?}", refused.errors);
}

/// `cards.get` carries the same spec document `cards.spec_get` serves — the stored spec, the
/// parsed scenarios and the DoD derived from the approved `card_done` evidence — so a card read
/// shows what the close gate will judge.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cards_get_carries_the_spec_and_its_derived_dod() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    record_executed_step(&pg, &seeded, &card, &run_id, "the-first-part").await;
    let step_id = record_executed_step(&pg, &seeded, &card, &run_id, "the-second-part").await;

    let requested = request_scenario_gate(
        &pg,
        &seeded,
        &card,
        json!([
            {"scenario": "the-first-part", "run_id": run_id},
            {"scenario": "the-second-part", "step_id": step_id},
        ]),
    )
    .await
    .expect("open the per-scenario gate");
    let gate = text(output(&requested.body), "id");
    approve(&pg, &seeded, &gate).await;

    let view = call(
        &pg,
        &seeded,
        request(seeded.user_id, "cards.get", json!({ "id": card })),
    )
    .await
    .expect("read the card");
    assert_eq!(view.status, 200, "{}", view.body);
    let spec = &output(&view.body)["work_package_spec"];
    assert_eq!(spec["spec"]["card_id"], card.as_str(), "{}", view.body);
    assert_eq!(spec["spec"]["story_persona"], "a delivery team");
    assert_eq!(
        spec["scenarios"].as_array().map(Vec::len),
        Some(2),
        "{}",
        view.body
    );
    assert_eq!(spec["scenarios"][0]["key"], "the-first-part");
    let verified: std::collections::BTreeMap<String, bool> = spec["dod"]
        .as_array()
        .expect("the DoD rows")
        .iter()
        .map(|row| {
            (
                text(row, "scenario"),
                row["verified"].as_bool().expect("a verified flag"),
            )
        })
        .collect();
    assert_eq!(verified.get("the-first-part"), Some(&true), "{view:?}");
    assert_eq!(verified.get("the-second-part"), Some(&true), "{view:?}");
    // No waiver was recorded, so the read model carries none: the field is absent, not null.
    assert!(
        spec.get("evidence_waiver").is_none(),
        "an evidenced gate records no waiver: {}",
        view.body
    );
}

/// §5.8: a work package is not born in `done`; it moves there through the `card_done` gate, and a
/// create in the done lane would bypass the move the gate judges.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_work_package_is_not_born_in_a_done_lane() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, _active, done) = board_and_lanes(&pg, &seeded).await;

    let refused = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "cards.create",
            json!({
                "board_id": board,
                "list_id": done,
                "name": format!("A work package born finished {}", Uuid::now_v7().simple()),
                "card_type_code": "delivery",
            }),
        ),
    )
    .await
    .expect_err("a work package cannot be created in done");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "card-create-not-allowed");
    assert!(
        refused.detail.contains("card_done"),
        "the refusal names the gate it would bypass: {}",
        refused.detail
    );

    let cards: i64 =
        sqlx::query_scalar("SELECT count(*) FROM card WHERE tenant_id = $1 AND list_id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&done).expect("the done lane id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the done lane's cards");
    assert_eq!(cards, 0, "a refused create writes no card");
}

/// The refusal is the work package's alone: the card type's code decides it, so a `feature` card
/// keeps the pre-existing behaviour of being creatable in any non-archive lane.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_non_delivery_card_may_be_created_in_a_done_lane() {
    let (pg, seeded) = fixture().await;
    let (board, _active, done) = board_and_lanes(&pg, &seeded).await;

    let created = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "cards.create",
            json!({
                "board_id": board,
                "list_id": done,
                "name": format!("A finished feature {}", Uuid::now_v7().simple()),
                "card_type_code": "feature",
            }),
        ),
    )
    .await
    .expect("a non-delivery card keeps its behaviour");
    assert_eq!(created.status, 201, "{}", created.body);
    assert_eq!(output(&created.body)["list_id"], done);
}

/// A duplicate is a birth too (§5.8): a work package cannot land in `done` by duplication,
/// while a non-delivery copy and a work-package copy into an active lane keep their behaviour.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_work_package_duplicate_is_not_born_in_a_done_lane() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (delivery, _) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let (feature, _) = create_card_of_type(&pg, &seeded, &board, &active, "feature").await;

    let refused = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "cards.duplicate",
            json!({ "id": delivery, "list_id": done }),
        ),
    )
    .await
    .expect_err("a work package cannot be duplicated into done");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "card-create-not-allowed");
    assert!(
        refused.detail.contains("card_done"),
        "the refusal names the gate it would bypass: {}",
        refused.detail
    );

    let cards: i64 =
        sqlx::query_scalar("SELECT count(*) FROM card WHERE tenant_id = $1 AND list_id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&done).expect("the done lane id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the done lane's cards");
    assert_eq!(cards, 0, "a refused duplicate writes no card");

    let copied = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "cards.duplicate",
            json!({ "id": feature, "list_id": done }),
        ),
    )
    .await
    .expect("a non-delivery duplicate keeps its behaviour");
    assert_eq!(copied.status, 201, "{}", copied.body);
    assert_eq!(output(&copied.body)["list_id"], done);

    let copied = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "cards.duplicate",
            json!({ "id": delivery, "list_id": active }),
        ),
    )
    .await
    .expect("a work package may be duplicated into an active lane");
    assert_eq!(copied.status, 201, "{}", copied.body);
    assert_eq!(output(&copied.body)["list_id"], active);
}

// ── #2605: a bound agent step records its declared scenario key, which is not proof ─────

/// The feature the agent-evidence test authors: one scenario named `P1.1`, whose stable key is
/// the name slug `p1-1` (the key a run plan and a step record).
const AGENT_FEATURE: &str = r#"Feature: the agent step evidence

  @verify=P1.1
  Scenario: P1.1
    Given a bound agent step
    When the step executes
    Then the scenario is evidenced
"#;

/// The output a step recorded.
async fn step_output(pg: &support::Pg, seeded: &support::Seeded, step: Uuid) -> Value {
    sqlx::query_scalar("SELECT output FROM run_step WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(step)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the step's output")
}

/// Replace a step's recorded output through the public action.
async fn edit_step_output(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    step: Uuid,
    output: Value,
) {
    let edited = call(
        pg,
        seeded,
        request_with(
            seeded.user_id,
            "runs.checkpoints_edit",
            json!({"run_id": run, "checkpoint_id": step, "fields": {"output": output}}),
            Some(Precondition::Version(1)),
        ),
    )
    .await
    .expect("the checkpoint edit is allowed");
    assert_eq!(edited.status, 200, "{}", edited.body);
}

/// `runs.checkpoints_edit` can make a failing step name a job that passed. The edit moves the
/// step off version 1, so the step proves nothing, and the same output on an unedited step
/// does.
// @verify=RUNEXEC.10
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_step_whose_output_was_edited_is_not_evidence() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    let params =
        support::work_package::scenario_params(&pg, &seeded, &card, "the-first-part").await;

    for (action, report) in [(
        conveyor_actions::media::RUN_GHERKIN,
        conveyor_actions::media::GHERKIN_REPORT,
    )] {
        let mut attempts = Vec::new();
        // A passing job for the first part, recorded on a step of the second, and a failing step.
        for (key, status) in [
            ("the-second-part", "succeeded"),
            ("the-first-part", "failed"),
        ] {
            attempts.push(
                support::work_package::record_bound_runner_step(
                    &pg,
                    &seeded,
                    &run_id,
                    key,
                    action,
                    action,
                    params.clone(),
                    status,
                    Some(report),
                )
                .await,
            );
        }
        let passing = step_output(&pg, &seeded, attempts[0]).await;
        let failing = attempts[1];
        edit_step_output(&pg, &seeded, &run_id, failing, passing).await;

        for (cited, code) in [
            (
                json!([{"scenario": "the-first-part", "step_id": failing}]),
                "gate_evidence_step_not_executed",
            ),
            (
                json!([{"scenario": "the-first-part", "run_id": run_id}]),
                "gate_evidence_run_not_executed",
            ),
            (json!([]), "work_package_evidence_unmet"),
        ] {
            let refused = request_scenario_gate(&pg, &seeded, &card, cited)
                .await
                .expect_err("an edited step proves nothing");
            assert_eq!(refused.status, 422, "{action}: {}", refused.detail);
            assert_eq!(refused.code, code, "{action}: {}", refused.detail);
            assert!(
                refused.detail.contains("edited afterwards"),
                "{action}: the refusal names the edit: {}",
                refused.detail
            );
        }
    }
    assert_eq!(card_done_gates(&pg, &seeded, &card).await, 0);

    // The edit is the only thing wrong: an unedited step that recorded a passing job is evidence.
    let executed = record_executed_step(&pg, &seeded, &card, &run_id, "the-first-part").await;
    let cited = json!([{"scenario": "the-first-part", "step_id": executed}]);
    let requested = request_scenario_gate(&pg, &seeded, &card, cited)
        .await
        .expect("an unedited executed step is evidence");
    assert_eq!(requested.status, 200, "{}", requested.body);
}

/// A step that dispatched the scenario's job is refused while the job has not passed, and the
/// refusal says what the job did, because such a step did execute something.
// @verify=RUNEXEC.11
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cited_step_whose_attempt_did_not_pass_is_refused_with_the_reason() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    let params =
        support::work_package::scenario_params(&pg, &seeded, &card, "the-first-part").await;
    let report = Some(conveyor_actions::media::GHERKIN_REPORT);
    for (status, report, reason) in [
        ("failed", report, "ran and did not succeed"),
        ("lost", None, "ran and did not succeed"),
        ("dispatched", None, "has not finished"),
        ("running", None, "has not finished"),
        ("reported", report, "has not finished"),
        ("succeeded", None, "without the report"),
    ] {
        let step = support::work_package::record_bound_runner_step(
            &pg,
            &seeded,
            &run_id,
            "the-first-part",
            conveyor_actions::media::RUN_GHERKIN,
            conveyor_actions::media::RUN_GHERKIN,
            params.clone(),
            status,
            report,
        )
        .await;
        let cited = json!([{"scenario": "the-first-part", "step_id": step}]);
        let refused = request_scenario_gate(&pg, &seeded, &card, cited)
            .await
            .expect_err("an attempt that did not pass proves nothing");
        assert_eq!(refused.status, 422, "{status}: {}", refused.detail);
        assert_eq!(refused.code, "gate_evidence_step_not_executed", "{status}");
        assert!(
            refused.detail.contains(reason),
            "{status}: the refusal says {reason:?}: {}",
            refused.detail
        );
    }
    let cited = json!([{"scenario": "the-first-part", "run_id": run_id}]);
    let refused = request_scenario_gate(&pg, &seeded, &card, cited)
        .await
        .expect_err("the run holds no attempt that passed");
    assert_eq!(refused.code, "gate_evidence_run_not_executed");
    assert_eq!(card_done_gates(&pg, &seeded, &card).await, 0);
}

/// Another card's executed step is not this card's evidence, and neither is this card's step when
/// the job it names was dispatched for the other card, although both specs have the same text.
// @verify=RUNEXEC.12
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cited_step_that_belongs_to_another_card_is_refused() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    let (other, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &other, ready_dor())
        .await
        .expect("the other card's spec is stored");
    let other_run = create_run(&pg, &seeded, &other)
        .await
        .expect("the other work package starts");
    assert_eq!(other_run.status, 201, "{}", other_run.body);
    let other_run = text(output(&other_run.body), "id");
    let foreign = record_executed_step(&pg, &seeded, &other, &other_run, "the-first-part").await;
    let foreign = Uuid::parse_str(&foreign).expect("the foreign step id");
    let borrowed = support::work_package::record_step(
        &pg,
        &seeded,
        &run_id,
        "the-first-part",
        conveyor_actions::media::RUN_GHERKIN,
        step_output(&pg, &seeded, foreign).await,
    )
    .await;

    for (step, code, reason) in [
        (foreign, "gate_evidence_not_live", "not this card's"),
        (
            borrowed,
            "gate_evidence_step_not_executed",
            "not dispatched for this card",
        ),
    ] {
        let cited = json!([{"scenario": "the-first-part", "step_id": step}]);
        let refused = request_scenario_gate(&pg, &seeded, &card, cited)
            .await
            .expect_err("another card's execution is not this card's evidence");
        assert_eq!(refused.status, 422, "{}", refused.detail);
        assert_eq!(refused.code, code, "{}", refused.detail);
        assert!(refused.detail.contains(reason), "{}", refused.detail);
    }
    assert_eq!(card_done_gates(&pg, &seeded, &card).await, 0);
}

/// Approving judges the evidence again. A gate requested before the rule, and one whose step was
/// edited after the request, cannot be approved; both can be rejected.
// @verify=RUNEXEC.13
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pending_gate_is_judged_again_when_it_is_approved() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    let human = support::reviewer_id(&pg).await;
    let decide = async |gate: &str, decision: &str| {
        let input = json!({"approval_id": gate, "decision": decision, "note": "judged again"});
        call(&pg, &seeded, request(human, "approvals.decide", input)).await
    };
    let state = async |gate: &str| -> (String, i64) {
        sqlx::query_as(
            "SELECT a.status, (SELECT count(*) FROM approval_decision d
                                WHERE d.tenant_id = a.tenant_id AND d.approval_id = a.id)
               FROM approval a WHERE a.tenant_id = $1 AND a.id = $2::uuid",
        )
        .bind(seeded.tenant_id)
        .bind(gate)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the gate's state")
    };

    // Requested before the rule: it cites a run that has no steps.
    let old = support::work_package::insert_pending_gate(
        &pg,
        &seeded,
        &card,
        json!({"evidence": [
            {"scenario": "the-first-part", "run_id": run_id},
            {"scenario": "the-second-part", "run_id": run_id},
        ], "evidence_source": "asserted"}),
    )
    .await;
    let refused = support::work_package::decide_as_reviewer_agent(&pg, &seeded, &old)
        .await
        .expect_err("a run that executed nothing cannot be approved");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "gate_evidence_run_not_executed");
    assert!(
        refused.detail.contains("reject it and request a new one"),
        "the refusal says what to do: {}",
        refused.detail
    );
    assert_eq!(
        state(&old).await,
        ("pending".to_owned(), 0),
        "the refused decision is rolled back"
    );
    let rejected = decide(&old, "reject")
        .await
        .expect("an old gate can be rejected");
    assert_eq!(rejected.status, 200, "{}", rejected.body);
    assert_eq!(state(&old).await.0, "rejected");

    // Requested on executed steps, then one step is edited before the person decides.
    let first = record_executed_step(&pg, &seeded, &card, &run_id, "the-first-part").await;
    record_executed_step(&pg, &seeded, &card, &run_id, "the-second-part").await;
    let requested = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect("both scenarios were executed");
    assert_eq!(requested.status, 200, "{}", requested.body);
    let gate = text(output(&requested.body), "id");
    support::work_package::seed_laya_decision(&pg, &seeded, &gate, "accepted").await;
    support::work_package::approve_as_reviewer_agent(&pg, &seeded, &gate).await;
    let first = Uuid::parse_str(&first).expect("the step id");
    let same = step_output(&pg, &seeded, first).await;
    edit_step_output(&pg, &seeded, &run_id, first, same).await;
    let refused = decide(&gate, "approve")
        .await
        .expect_err("a step edited after the request cannot be approved");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "gate_evidence_step_not_executed");
    assert_eq!(
        state(&gate).await,
        ("pending".to_owned(), 1),
        "only the reviewer agent's earlier decision is stored"
    );
}

/// A router stub answering one short assistant message.
async fn agent_router() -> String {
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(|| async {
            axum::Json(json!({
                "id": "chatcmpl-agent-evidence",
                "choices": [{
                    "index": 0,
                    "message": {"role": "assistant", "content": "the agent draft"},
                    "finish_reason": "stop"
                }],
                "usage": {"total_tokens": 7}
            }))
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind router stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

async fn seed_evidence_agent(pg: &support::Pg, seeded: &support::Seeded) -> (Uuid, Uuid) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (capability_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'cap.agent_evidence', 'Agent evidence', 'active') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("capability");
    let (agent_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, allowed_actions,
              max_iterations, timeout_secs)
         VALUES ($1, $2, 'agent_evidence', 'tool_agent', 'active', 'router/medium', 'agent@1',
                 '{}', 3, 60)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(capability_id)
    .fetch_one(&mut *tx)
    .await
    .expect("agent");
    tx.commit().await.expect("commit");
    (capability_id, agent_id)
}

async fn seed_evidence_job(pg: &support::Pg, seeded: &support::Seeded) -> (Uuid, Uuid) {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let industry = conveyor_store::organisation::industry_create_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::organisation::NewIndustry {
            key: "ind-agent-evidence".to_owned(),
            name: "Industry".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("industry");
    let department = conveyor_store::actions::department_create(
        &mut tx,
        seeded.tenant,
        &conveyor_store::actions::NewDepartment {
            name: "delivery",
            parent_id: None,
            industry_id: Some(industry.id),
            ordinal: Some(1),
            is_primary: true,
        },
    )
    .await
    .expect("department");
    let job = conveyor_store::organisation::job_create_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::organisation::NewJob {
            job_key: "agent_evidence_job".to_owned(),
            industry_id: industry.id,
            family: "engineering".to_owned(),
            title: "Agent evidence job".to_owned(),
            status: "active".to_owned(),
            definition: json!({
                "executor_kind": "internal_agent",
                "prompt_recipe": "agent@1",
                "model_ref": "router/release",
                "title": "Agent evidence job",
                "charter": "produce the evidence",
                "limits": {"cost_budget_usd": 100}
            }),
            meta: json!({}),
            departments: vec![conveyor_store::organisation::PlacementIn {
                department_id: department.id,
                ordinal: 1,
                is_primary: true,
            }],
        },
    )
    .await
    .expect("job");
    let release =
        conveyor_store::organisation::job_release_publish_tx(&mut tx, seeded.tenant, job.id)
            .await
            .expect("release");
    tx.commit().await.expect("commit");
    (job.id, release.id)
}

async fn bind_evidence_agent(
    pg: &support::Pg,
    seeded: &support::Seeded,
    job: Uuid,
    release: Uuid,
    agent: Uuid,
    capability: Uuid,
) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let binding = conveyor_store::organisation::job_binding_create_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::organisation::NewBinding {
            job_id: job,
            release_id: release,
            executor_kind: conveyor_domain::executor::ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(agent),
            capability_id: Some(capability),
            meta: json!({"limits": {"cost_budget_usd": 1.0}}),
            status: conveyor_domain::organisation::BindingStatus::Active,
        },
        &conveyor_domain::executor::Registry::builtin(),
    )
    .await
    .expect("binding");
    tx.commit().await.expect("commit");
    binding.id
}

async fn put_agent_spec(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
) -> Result<InvokeOutcome, ActionError> {
    call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "cards.spec_put",
            json!({
                "card_id": card,
                "story_persona": "a delivery team",
                "story_action": "the bound agent step to close its work package",
                "story_benefit": "a successful agent step is the package's acceptance evidence",
                "feature": AGENT_FEATURE,
                "dor": ready_dor(),
            }),
        ),
    )
    .await
}

async fn start_scenario_agent_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
    binding: Uuid,
    plan: Option<&[&str]>,
) -> Uuid {
    let mut input = json!({
        "card_id": card,
        "job_binding_id": binding,
        "inputs": {"brief": "close the work package"}
    });
    if let Some(plan) = plan {
        input["scenario_keys"] = json!(plan);
    }
    let created = call(pg, seeded, request(seeded.user_id, "runs.create", input))
        .await
        .expect("create the bound run");
    assert_eq!(created.status, 201, "{}", created.body);
    let expected = plan.map(|keys| keys.to_vec()).unwrap_or_default();
    assert_eq!(
        output(&created.body)["scenario_keys"],
        json!(expected),
        "{}",
        created.body
    );
    assert_eq!(
        output(&created.body)["work_package_spec_version"],
        1,
        "{}",
        created.body
    );
    Uuid::parse_str(&text(output(&created.body), "id")).expect("the run id")
}

/// The approval's derived evidence and its source marker.
async fn approval_evidence_and_source(
    pg: &support::Pg,
    seeded: &support::Seeded,
    approval: &str,
) -> (Option<Value>, Option<String>) {
    sqlx::query_as(
        "SELECT meta -> 'evidence', meta ->> 'evidence_source'
           FROM approval WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(approval)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the approval's derived evidence and source")
}

/// An agent step that only states that a scenario passed never counts as proof, whether the
/// request cites the step, cites its run or names no evidence (owner ruling 2026-12-30). It
/// replaces the 2026-12-15 amendment that AG5.3, AG6.1 and AG6.3 asserted (conveyor#2691). The
/// declared key still lands on the succeeded step, and an executed step still closes the card.
// @verify=RUNEXEC.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_agent_step_that_only_states_the_scenario_passed_is_refused() {
    let (pg, seeded) = fixture().await;
    let router = agent_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_agent_spec(&pg, &seeded, &card)
        .await
        .expect("the work-package spec is stored");
    let (capability, agent) = seed_evidence_agent(&pg, &seeded).await;
    let (job, release) = seed_evidence_job(&pg, &seeded).await;
    let binding = bind_evidence_agent(&pg, &seeded, job, release, agent, capability).await;
    let run = start_scenario_agent_run(&pg, &seeded, &card, binding, Some(&["p1-1"])).await;

    conveyor_actions::executor::execute_run(&pg.runtime, seeded.tenant, APP_KEY, run)
        .await
        .expect("run.execute");

    let (status, run_plan, step_id, keys): (String, Vec<String>, Uuid, Vec<String>) = {
        let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row: (String, Vec<String>, Uuid, Vec<String>) = sqlx::query_as(
            "SELECT r.status, r.scenario_keys, s.id, s.scenario_keys
               FROM run r
               JOIN run_step s ON s.tenant_id = r.tenant_id AND s.run_id = r.id
              WHERE r.tenant_id = $1 AND r.id = $2 AND s.position = 1 AND s.attempt = 1",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("the finished run and its step");
        tx.commit().await.expect("commit");
        row
    };
    assert_eq!(status, "succeeded", "the bound agent run succeeds");
    assert_eq!(
        run_plan,
        vec!["p1-1".to_owned()],
        "the run records the explicit §5.8 plan snapshot it executes"
    );
    assert_eq!(
        keys,
        vec!["p1-1".to_owned()],
        "the step records the scenario key its run declared"
    );

    for (cited, code) in [
        (
            json!([{"scenario": "p1-1", "step_id": step_id.to_string()}]),
            "gate_evidence_step_not_executed",
        ),
        (
            json!([{"scenario": "p1-1", "run_id": run.to_string()}]),
            "gate_evidence_run_not_executed",
        ),
        (json!([]), "work_package_evidence_unmet"),
    ] {
        let refused = request_scenario_gate(&pg, &seeded, &card, cited)
            .await
            .expect_err("an agent step's statement is not proof");
        assert_eq!(refused.status, 422, "{code}: {}", refused.detail);
        assert_eq!(refused.code, code, "{}", refused.detail);
        assert!(
            refused
                .detail
                .contains("an agent step only states that the scenario passed"),
            "{code}: the refusal says why an agent step does not count: {}",
            refused.detail
        );
    }
    assert_eq!(card_done_gates(&pg, &seeded, &card).await, 0);

    // The same card closes once a scenario executor has run the scenario, and the derived
    // evidence names that step, not the agent's.
    let executed = record_executed_step(&pg, &seeded, &card, &run.to_string(), "p1-1").await;
    let requested = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect("the executed step is the package's evidence");
    assert_eq!(requested.status, 200, "{}", requested.body);
    let gate = text(output(&requested.body), "id");
    let (evidence, source) = approval_evidence_and_source(&pg, &seeded, &gate).await;
    assert_eq!(
        evidence,
        Some(json!([{
            "scenario": "p1-1", "step_id": executed, "basis": "run by a runner job",
            "issue": "no issue on record to compare with",
            "maker": "recorded: the maker cannot approve this card",
        }]))
    );
    assert_eq!(source.as_deref(), Some("executed"));
    approve(&pg, &seeded, &gate).await;
    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("an executed step closes the work package");
    assert_eq!(moved.status, 200, "{}", moved.body);
    assert_eq!(output(&moved.body)["list_id"], done);
}

/// An approval given under the 2026-12-15 amendment stands: a stored gate that cites an agent
/// step as `asserted` evidence is not re-judged and still closes its card.
// @verify=RUNEXEC.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_already_approved_gate_citing_an_agent_step_still_closes() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_spec(&pg, &seeded, &card, ready_dor())
        .await
        .expect("a ready spec is stored");
    let run = create_run(&pg, &seeded, &card)
        .await
        .expect("a ready work package starts");
    assert_eq!(run.status, 201, "{}", run.body);
    let run_id = text(output(&run.body), "id");
    let mut evidence = Vec::new();
    for key in ["the-first-part", "the-second-part"] {
        let step = support::work_package::record_step(
            &pg,
            &seeded,
            &run_id,
            key,
            "agent.run",
            json!({"ok": true}),
        )
        .await;
        evidence.push(json!({"scenario": key, "step_id": step.to_string()}));
    }
    approve_gate(
        &pg,
        &seeded,
        &card,
        json!({"evidence": evidence, "evidence_source": "asserted"}),
    )
    .await;

    let spec = get_spec(&pg, &seeded, &card).await.expect("read the spec");
    assert!(
        dod_verified(&spec.body).values().all(|verified| *verified),
        "a stored gate is not re-judged: {}",
        spec.body
    );
    assert_eq!(output(&spec.body)["evidence_source"], json!("asserted"));
    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("the approved gate still opens the done lane");
    assert_eq!(moved.status, 200, "{}", moved.body);
}

/// @verify=AG6.2 — a bound agent step that records no scenario key still fails closed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn agent_step_without_scenario_key_fails_closed() {
    let (pg, seeded) = fixture().await;
    let router = agent_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router, None).await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_agent_spec(&pg, &seeded, &card)
        .await
        .expect("the work-package spec is stored");
    let (capability, agent) = seed_evidence_agent(&pg, &seeded).await;
    let (job, release) = seed_evidence_job(&pg, &seeded).await;
    let binding = bind_evidence_agent(&pg, &seeded, job, release, agent, capability).await;
    let run = start_scenario_agent_run(&pg, &seeded, &card, binding, None).await;

    conveyor_actions::executor::execute_run(&pg.runtime, seeded.tenant, APP_KEY, run)
        .await
        .expect("run.execute");

    let (status, keys): (String, Vec<String>) = {
        let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let row: (String, Vec<String>) = sqlx::query_as(
            "SELECT r.status, s.scenario_keys
               FROM run r
               JOIN run_step s ON s.tenant_id = r.tenant_id AND s.run_id = r.id
              WHERE r.tenant_id = $1 AND r.id = $2 AND s.position = 1 AND s.attempt = 1",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(run)
        .fetch_one(&mut *tx)
        .await
        .expect("the finished run and its step");
        tx.commit().await.expect("commit");
        row
    };
    assert_eq!(status, "succeeded", "the bound agent run succeeds");
    assert!(
        keys.is_empty(),
        "an undeclared bound agent step records no keys: {keys:?}"
    );

    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a step with no scenario key proves nothing");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains("p1-1"),
        "the refusal names the uncovered scenario: {}",
        refused.detail
    );
}

/// An unbound run's agent step is refused as well: no agent step counts, bound or not.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unbound_agent_step_does_not_prove_a_scenario() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    put_agent_spec(&pg, &seeded, &card)
        .await
        .expect("the work-package spec is stored");
    let created = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "runs.create",
            json!({ "card_id": card, "scenario_keys": ["p1-1"] }),
        ),
    )
    .await
    .expect("create the unbound run");
    assert_eq!(created.status, 201, "{}", created.body);
    let run = text(output(&created.body), "id");
    sqlx::query("UPDATE run SET status = 'succeeded' WHERE tenant_id = $1 AND id = $2::uuid")
        .bind(seeded.tenant_id)
        .bind(&run)
        .execute(&pg.super_pool)
        .await
        .expect("finish the unbound run");
    let _step = record_run_step(&pg, &seeded, &run, "p1-1").await;

    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("an unbound agent step's statement is not proof");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains("p1-1"),
        "the refusal names the uncovered scenario: {}",
        refused.detail
    );
}

// ── proof-bridge acceptance (issue #2718) ─────────────────────────────────────────────────

/// @verify=PBF-10.4 — AS-10 svc-10.4: completion without evidence is refused with 409 and the
/// card is not marked done.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn done_without_evidence_is_refused_with_409_and_the_card_is_not_done() {
    let (pg, seeded) = fixture().await;
    set_dod(
        &pg,
        &seeded,
        json!({ "acceptance": ["DONE: the work is finished"] }),
    )
    .await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card(&pg, &seeded, &board, &active).await;

    let refused = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect_err("a card with no evidence linked is refused with 409");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "card_done_criteria_unmet");

    let card_uuid = Uuid::parse_str(&card).expect("card uuid");
    let stored: (Uuid, i64) =
        sqlx::query_as("SELECT list_id, version FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(card_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the card after the refusal");
    assert_eq!(
        stored.0,
        Uuid::parse_str(&active).expect("active uuid"),
        "the card is still in its active lane"
    );
    assert_eq!(stored.1, version, "the refused move wrote nothing");
    assert_ne!(
        stored.0,
        Uuid::parse_str(&done).expect("done uuid"),
        "the card is not marked done"
    );
}

/// @verify=PBF-10.4-KERNEL — AS-10 svc-10.4: every cards.move refusal is the extracted kernel's
/// decision mapped to 409 and no card change is stored; cards.rs carries no duplicate
/// archived-card refusal and does not bypass the kernel for a same-kind move.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_cards_move_refusal_is_the_kernel_decision() {
    let (pg, seeded) = fixture().await;
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;

    // Read every lane kind the delivery board carries, and add a waiting lane for the
    // missing-matrix-row case and a second active lane for the same-kind case.
    let board_doc = call(
        &pg,
        &seeded,
        request(seeded.user_id, "boards.get", json!({"id": board})),
    )
    .await
    .expect("read the board");
    assert_eq!(board_doc.status, 200, "{}", board_doc.body);
    let lists = output(&board_doc.body)["lists"]
        .as_array()
        .expect("lists")
        .clone();
    let lane = |kind: &str| {
        lists
            .iter()
            .find(|row| row["list"]["kind"] == kind)
            .map(|row| text(&row["list"], "id"))
            .unwrap_or_else(|| panic!("no {kind} lane in {}", board_doc.body))
    };
    let intake = lane("intake");
    let waiting = lane("waiting");
    let created_second_active = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "lists.create",
            json!({"board_id": board, "name": "Second active", "kind": "active", "after_id": active}),
        ),
    )
    .await
    .expect("create the second active lane");
    assert_eq!(
        created_second_active.status, 201,
        "{}",
        created_second_active.body
    );
    let second_active = text(output(&created_second_active.body), "id");

    // 1. archived card: the kernel's Archived decision maps to 409 card-move-not-allowed.
    let (archived_card, archived_version) =
        create_card_of_type(&pg, &seeded, &board, &active, "feature").await;
    sqlx::query("UPDATE card SET archived_at = now() WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&archived_card).expect("card uuid"))
        .execute(&pg.super_pool)
        .await
        .expect("archive the card");
    let before = card_row_state(&pg, seeded.tenant_id, &archived_card).await;
    let refused = call(
        &pg,
        &seeded,
        request_with(
            seeded.user_id,
            "cards.move",
            json!({"id": archived_card, "list_id": done}),
            Some(Precondition::Version(archived_version)),
        ),
    )
    .await
    .expect_err("an archived card is refused");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "card-move-not-allowed");
    assert!(refused.detail.contains("archived"), "{}", refused.detail);
    assert_eq!(
        card_row_state(&pg, seeded.tenant_id, &archived_card).await,
        before,
        "no card change stored"
    );

    // 2. unknown card type (the matrix resolved for another type): 409, nothing stored.
    let orphan_type_id: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'orphan_kernel', 'Orphan kernel type') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the orphan card type");
    let (unknown_card, unknown_version) =
        create_card_of_type(&pg, &seeded, &board, &active, "orphan_kernel").await;
    let before = card_row_state(&pg, seeded.tenant_id, &unknown_card).await;
    let refused = call(
        &pg,
        &seeded,
        request_with(
            seeded.user_id,
            "cards.move",
            json!({"id": unknown_card, "list_id": done}),
            Some(Precondition::Version(unknown_version)),
        ),
    )
    .await
    .expect_err("a card whose type has no rules is refused");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "card-move-not-allowed");
    assert_eq!(
        card_row_state(&pg, seeded.tenant_id, &unknown_card).await,
        before,
        "no card change stored"
    );
    let _ = orphan_type_id;

    // 3. missing matrix row (a bug card leaving a waiting lane the bug matrix omits).
    let (missing_row_card, missing_row_version) =
        create_card_of_type(&pg, &seeded, &board, &waiting, "bug").await;
    let before = card_row_state(&pg, seeded.tenant_id, &missing_row_card).await;
    let refused = call(
        &pg,
        &seeded,
        request_with(
            seeded.user_id,
            "cards.move",
            json!({"id": missing_row_card, "list_id": active}),
            Some(Precondition::Version(missing_row_version)),
        ),
    )
    .await
    .expect_err("a lane with no matrix row is refused");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "card-move-not-allowed");
    assert_eq!(
        card_row_state(&pg, seeded.tenant_id, &missing_row_card).await,
        before,
        "no card change stored"
    );

    // 4. disallowed destination (active → intake is not listed).
    let (disallowed_card, disallowed_version) =
        create_card_of_type(&pg, &seeded, &board, &active, "feature").await;
    let before = card_row_state(&pg, seeded.tenant_id, &disallowed_card).await;
    let refused = call(
        &pg,
        &seeded,
        request_with(
            seeded.user_id,
            "cards.move",
            json!({"id": disallowed_card, "list_id": intake}),
            Some(Precondition::Version(disallowed_version)),
        ),
    )
    .await
    .expect_err("a destination the matrix does not list is refused");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "card-move-not-allowed");
    assert_eq!(
        card_row_state(&pg, seeded.tenant_id, &disallowed_card).await,
        before,
        "no card change stored"
    );

    // 5. same-kind move (active → another active lane): a reorder is still routed through
    // the kernel, which allows it when the row exists and the card is movable.
    let (same_kind_card, same_kind_version) =
        create_card_of_type(&pg, &seeded, &board, &active, "feature").await;
    let before = card_row_state(&pg, seeded.tenant_id, &same_kind_card).await;
    let moved = call(
        &pg,
        &seeded,
        request_with(
            seeded.user_id,
            "cards.move",
            json!({"id": same_kind_card, "list_id": second_active}),
            Some(Precondition::Version(same_kind_version)),
        ),
    )
    .await
    .expect("a same-kind reorder is allowed through the kernel");
    assert_eq!(moved.status, 200, "{}", moved.body);
    let after = card_row_state(&pg, seeded.tenant_id, &same_kind_card).await;
    assert_eq!(
        after.0,
        Uuid::parse_str(&second_active).expect("second active uuid"),
        "the reordered card lands in the second active lane"
    );
    assert_eq!(after.1, before.1 + 1, "the allowed move bumps the version");

    // A same-kind move on an archived card is the kernel's Archived decision: 409 and no
    // change stored (cards.rs carries no local archived-card refusal).
    let (archived_same_kind, archived_same_kind_version) =
        create_card_of_type(&pg, &seeded, &board, &active, "feature").await;
    sqlx::query("UPDATE card SET archived_at = now() WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&archived_same_kind).expect("card uuid"))
        .execute(&pg.super_pool)
        .await
        .expect("archive the card");
    let before = card_row_state(&pg, seeded.tenant_id, &archived_same_kind).await;
    let refused = call(
        &pg,
        &seeded,
        request_with(
            seeded.user_id,
            "cards.move",
            json!({"id": archived_same_kind, "list_id": second_active}),
            Some(Precondition::Version(archived_same_kind_version)),
        ),
    )
    .await
    .expect_err("an archived card cannot reorder");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "card-move-not-allowed");
    assert!(refused.detail.contains("archived"), "{}", refused.detail);
    assert_eq!(
        card_row_state(&pg, seeded.tenant_id, &archived_same_kind).await,
        before,
        "no card change stored"
    );

    // The source carries no duplicate archived-card refusal and calls the kernel before any
    // kind-change branch.
    let source = include_str!("../src/board/cards.rs");
    assert!(
        !source.contains("an archived card must be restored before it can move"),
        "cards.rs must not duplicate the kernel's archived-card refusal"
    );
    let move_body = source
        .split("async fn cards_move(")
        .nth(1)
        .expect("cards_move in source");
    let kernel = move_body
        .find("matrix::ensure_move(&current.card, from.list.kind, to.list.kind, &rules)?;")
        .expect("cards_move calls the kernel");
    let kind_branch = move_body
        .find("if from.list.kind != to.list.kind")
        .expect("cards_move has the kind-change branch");
    assert!(
        kernel < kind_branch,
        "cards_move must route every move through the kernel before the kind-change branch"
    );
}

async fn card_row_state(pg: &support::Pg, tenant_id: Uuid, card: &str) -> (Uuid, i64) {
    sqlx::query_as("SELECT list_id, version FROM card WHERE tenant_id = $1 AND id = $2")
        .bind(tenant_id)
        .bind(Uuid::parse_str(card).expect("card uuid"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the card state")
}
