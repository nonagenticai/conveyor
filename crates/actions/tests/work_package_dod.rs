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
use conveyor_store::begin_scoped;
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

// ── §5.8 (conveyor#1589): the close gate's evidence is produced by a run ──────────────────

/// Record one succeeded step on `run` through the store's own writers, so the run's plan guard
/// and the database CHECKs apply exactly as they do to a real execution.
async fn record_step(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    key: &str,
    action: &str,
    output: Value,
) -> Uuid {
    use conveyor_store::workflow::run::{NewWorkflowStep, finish_step_tx, start_step_tx};
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let run_id = Uuid::parse_str(run).expect("run id");
    let (position,): (i32,) =
        sqlx::query_as("SELECT coalesce(max(position), 0) + 1 FROM run_step WHERE run_id = $1")
            .bind(run_id)
            .fetch_one(&mut *tx)
            .await
            .expect("the next position");
    let step = start_step_tx(
        &mut tx,
        seeded.tenant,
        run_id,
        &NewWorkflowStep {
            position,
            attempt: 1,
            node_id: Some(format!("verify-{key}")),
            action: action.to_owned(),
            input: json!({"step": key}),
            input_hash: None,
            scenario_keys: vec![key.to_owned()],
        },
    )
    .await
    .expect("start the step");
    finish_step_tx(
        &mut tx,
        seeded.tenant,
        run_id,
        position,
        1,
        "succeeded",
        &output,
        None,
        Some(0),
        None,
    )
    .await
    .expect("finish the step");
    tx.commit().await.expect("commit");
    step
}

/// A succeeded step whose action dispatched a runner job the attempt verifies — the only way a
/// declaration proves a scenario after the owner's 2026-12-06 rule. The media kind additionally
/// carries the `report.json` artefact the executor writes.
async fn record_runner_step(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    key: &str,
) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let job_id = conveyor_store::jobs::enqueue_tx(
        &mut tx,
        seeded.tenant,
        conveyor_actions::media::RUN_GHERKIN,
        &Uuid::now_v7().to_string(),
        json!({}),
        None,
        2,
    )
    .await
    .expect("enqueue the media job")
    .expect("a fresh job");
    tx.commit().await.expect("commit");
    let step = record_step(
        pg,
        seeded,
        run,
        key,
        conveyor_actions::media::RUN_GHERKIN,
        json!({"job_id": job_id.to_string(), "kind": conveyor_actions::media::RUN_GHERKIN}),
    )
    .await;
    sqlx::query(
        "INSERT INTO runner_run
             (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status,
              progress, result)
         VALUES ($1, $2, 1, 'media', 'ns', 'job', '{}'::jsonb, 'succeeded', '{}'::jsonb,
                 jsonb_build_object('artefacts',
                                    jsonb_build_array(jsonb_build_object('name', $3))))",
    )
    .bind(seeded.tenant_id)
    .bind(job_id)
    .bind(conveyor_actions::media::GHERKIN_REPORT)
    .execute(&pg.super_pool)
    .await
    .expect("the succeeded attempt with the report");
    step
}

/// A succeeded step that merely *names* a runner job some other action returned: `publish.status`
/// returns a real job id without dispatching one, so the scenario executor's allow-list is what
/// refuses it.
async fn record_referenced_job_step(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    key: &str,
) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let job_id = conveyor_store::jobs::enqueue_tx(
        &mut tx,
        seeded.tenant,
        conveyor_actions::publish::PUBLISH_KIND,
        &Uuid::now_v7().to_string(),
        json!({}),
        None,
        2,
    )
    .await
    .expect("enqueue the publish job")
    .expect("a fresh job");
    tx.commit().await.expect("commit");
    let step = record_step(
        pg,
        seeded,
        run,
        key,
        "publish.status",
        json!({"job_id": job_id.to_string(), "kind": conveyor_actions::publish::PUBLISH_KIND}),
    )
    .await;
    sqlx::query(
        "INSERT INTO runner_run
             (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status,
              progress, result)
         VALUES ($1, $2, 1, 'publish', 'ns', 'job', '{}'::jsonb, 'succeeded', '{}'::jsonb, NULL)",
    )
    .bind(seeded.tenant_id)
    .bind(job_id)
    .execute(&pg.super_pool)
    .await
    .expect("the succeeded attempt");
    step
}

/// The approval's derived evidence and its source marker.
async fn approval_meta(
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
    .expect("the approval meta")
}

/// @verify=bdd-evidence-derived — evidence is derived from the steps that verified the scenarios.
///
/// The served snapshot's own projection (the record P4 reads) is proven in
/// `crates/store/tests/snapshot_scope.rs::the_public_dod_row_states_the_evidence_source`; this
/// action read is the application projection, not the served record.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn evidence_is_derived_from_the_steps_that_verified_the_scenarios() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIOS, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["the-first-part", "the-second-part"]).await;
    let first = record_runner_step(&pg, &seeded, &run, "the-first-part").await;
    let second = record_runner_step(&pg, &seeded, &run, "the-second-part").await;

    let gate = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect("the request derives its evidence");
    assert_eq!(gate.status, 200, "{}", gate.body);

    let (evidence, source) = approval_meta(&pg, &seeded, &text(output(&gate.body), "id")).await;
    let evidence = evidence.expect("the derived evidence is on the approval");
    let rows = evidence.as_array().expect("evidence is an array");
    assert_eq!(rows.len(), 2, "{evidence}");
    assert_eq!(rows[0]["scenario"], json!("the-first-part"));
    assert_eq!(rows[0]["step_id"], json!(first.to_string()));
    assert_eq!(rows[1]["scenario"], json!("the-second-part"));
    assert_eq!(rows[1]["step_id"], json!(second.to_string()));
    assert_eq!(source.as_deref(), Some("executed"));
    // The DoD read model is the approved gate's projection, so the gate is decided first.
    approve(&pg, &seeded, &text(output(&gate.body), "id")).await;

    // The DoD read model (what the served record and the web view read) states the source, so
    // `executed` is a fact a reader can act on rather than a write-only marker.
    let read = call(
        &pg,
        &seeded,
        request(seeded.user_id, "cards.spec_get", json!({"card_id": card})),
    )
    .await
    .expect("read the spec");
    assert_eq!(read.status, 200, "{}", read.body);
    assert_eq!(
        output(&read.body)["evidence_source"],
        json!("executed"),
        "the DoD read model states executed evidence"
    );
    assert_eq!(
        output(&read.body)["dod"][0]["source"],
        json!("executed"),
        "the DoD row itself states it was executed"
    );
}

/// @verify=bdd-evidence-unmet — an unverified scenario blocks the close request by name.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unverified_scenario_blocks_the_request() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIOS, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["the-first-part", "the-second-part"]).await;
    let _first = record_runner_step(&pg, &seeded, &run, "the-first-part").await;

    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("the second scenario has no succeeded step");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains("the-second-part"),
        "{}",
        refused.detail
    );
    let approvals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND card_id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count approvals");
    assert_eq!(approvals, 0, "a refused derivation writes no approval");
}

/// @verify=bdd-evidence-asserted — a hand-typed citation is accepted and marked asserted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hand_typed_citation_is_accepted_and_marked_asserted() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIOS, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["the-first-part", "the-second-part"]).await;
    let first = record_step(
        &pg,
        &seeded,
        &run,
        "the-first-part",
        "cards.get",
        json!({"ok": true}),
    )
    .await;

    let gate = request_scenario_gate(
        &pg,
        &seeded,
        &card,
        json!([{"scenario": "the-first-part", "step_id": first}]),
    )
    .await
    .expect("the hand-typed citation is this card's step");
    assert_eq!(gate.status, 200, "{}", gate.body);
    let (_, source) = approval_meta(&pg, &seeded, &text(output(&gate.body), "id")).await;
    assert_eq!(source.as_deref(), Some("asserted"));
    // The DoD read model is the approved gate's projection, so the gate is decided first.
    approve(&pg, &seeded, &text(output(&gate.body), "id")).await;

    // The read model is where the override is counted: a DoD served from hand-typed evidence
    // says `asserted`, so a reader can tell an override from an execution.
    let read = call(
        &pg,
        &seeded,
        request(seeded.user_id, "cards.spec_get", json!({"card_id": card})),
    )
    .await
    .expect("read the spec");
    assert_eq!(read.status, 200, "{}", read.body);
    assert_eq!(
        output(&read.body)["evidence_source"],
        json!("asserted"),
        "the DoD read model states asserted evidence"
    );
    assert_eq!(
        output(&read.body)["dod"][0]["source"],
        json!("asserted"),
        "the DoD row itself states it was asserted"
    );
    assert!(
        output(&read.body)["dod"][1].get("source").is_none(),
        "an unverified row states no source"
    );
}

/// @verify=bdd-evidence-asserted — a waiver is accepted and marked asserted without `require_evidence`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_waiver_is_recorded_and_marked_asserted_without_require_evidence() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIOS, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let _run = run_to_success(&pg, &seeded, &card, &["the-first-part", "the-second-part"]).await;

    // No `require_evidence`: a `card_done` waiver is stored regardless, because the done move
    // requires one either way.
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
                "evidence_waiver_reason": "verified by inspection",
            }),
        ),
    )
    .await
    .expect("the waiver opens the gate");
    assert_eq!(requested.status, 200, "{}", requested.body);
    let approval = text(output(&requested.body), "id");
    let (source, waiver): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT meta ->> 'evidence_source', meta ->> 'evidence_waiver'
           FROM approval WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&approval)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the approval meta");
    assert_eq!(source.as_deref(), Some("asserted"));
    assert_eq!(waiver.as_deref(), Some("verified by inspection"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_browser_step_needs_a_succeeded_attempt_with_the_report() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, ONE_SCENARIO, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["one-spec-per-card"]).await;

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let job_id = conveyor_store::jobs::enqueue_tx(
        &mut tx,
        seeded.tenant,
        conveyor_actions::media::RUN_GHERKIN,
        &Uuid::now_v7().to_string(),
        json!({}),
        None,
        2,
    )
    .await
    .expect("enqueue the media job")
    .expect("a fresh job");
    tx.commit().await.expect("commit");
    let step = record_step(
        &pg,
        &seeded,
        &run,
        "one-spec-per-card",
        conveyor_actions::media::RUN_GHERKIN,
        json!({"job_id": job_id.to_string(), "kind": conveyor_actions::media::RUN_GHERKIN}),
    )
    .await;
    sqlx::query(
        "INSERT INTO runner_run
             (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status,
              progress, result)
         VALUES ($1, $2, 1, 'media', 'ns', 'job', '{}'::jsonb, 'running', '{}'::jsonb, NULL)",
    )
    .bind(seeded.tenant_id)
    .bind(job_id)
    .execute(&pg.super_pool)
    .await
    .expect("the dispatched attempt");

    // A running attempt proves nothing.
    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a running attempt proves nothing");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");

    // A failed attempt proves nothing either — even when it carries the report: the runner
    // uploads the report on the failure path, so the status, not the artefact, is the verdict.
    sqlx::query(
        "UPDATE runner_run
            SET status = 'failed',
                result = '{\"artefacts\": [{\"name\": \"report.json\"}]}'::jsonb
          WHERE tenant_id = $1 AND job_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(job_id)
    .execute(&pg.super_pool)
    .await
    .expect("the failed attempt with the report");
    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a failed attempt proves nothing, report or no report");
    assert_eq!(refused.code, "work_package_evidence_unmet");

    // A succeeded attempt with no report is not the verdict either: the artefact is what the
    // scenario's declaration is checked against, so success alone proves nothing.
    sqlx::query(
        "UPDATE runner_run SET status = 'succeeded', result = '{\"artefacts\": []}'::jsonb
          WHERE tenant_id = $1 AND job_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(job_id)
    .execute(&pg.super_pool)
    .await
    .expect("the succeeded attempt without the report");
    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a succeeded attempt without the report proves nothing");
    assert_eq!(refused.code, "work_package_evidence_unmet");

    // Only a succeeded attempt carrying the report is the scenario's verdict.
    sqlx::query(
        "UPDATE runner_run SET status = 'succeeded', result = $3
          WHERE tenant_id = $1 AND job_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(job_id)
    .bind(json!({"artefacts": [{"name": conveyor_actions::media::GHERKIN_REPORT}]}))
    .execute(&pg.super_pool)
    .await
    .expect("the succeeded attempt");
    let gate = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect("the report proves the scenario");
    assert_eq!(gate.status, 200, "{}", gate.body);
    let (evidence, source) = approval_meta(&pg, &seeded, &text(output(&gate.body), "id")).await;
    let evidence = evidence.expect("the derived evidence");
    let rows = evidence.as_array().expect("evidence is an array");
    assert_eq!(rows.len(), 1, "{evidence}");
    assert_eq!(rows[0]["scenario"], json!("one-spec-per-card"));
    assert_eq!(rows[0]["step_id"], json!(step.to_string()));
    assert_eq!(source.as_deref(), Some("executed"));
}

/// A step that succeeded under an older spec version proves nothing about the current one: the
/// run pins the version it started from, and moving the spec moves the plan the close gate reads.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stale_spec_version_does_not_prove_a_scenario() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIOS, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["the-first-part", "the-second-part"]).await;
    let _first = record_runner_step(&pg, &seeded, &run, "the-first-part").await;
    let _second = record_runner_step(&pg, &seeded, &run, "the-second-part").await;

    // The spec moves after the run pinned version 1: the run's steps are now stale evidence.
    let bumped = put_spec(
        &pg,
        &seeded,
        &card,
        TWO_SCENARIOS,
        Some(Precondition::Version(1)),
    )
    .await;
    assert_eq!(bumped.status, 200, "{}", bumped.body);

    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a step under the old spec version proves nothing");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains("the-first-part") && refused.detail.contains("the-second-part"),
        "the refusal names the scenarios: {}",
        refused.detail
    );
}

/// @verify=bdd-evidence-runner-required — a step that ran nothing on the runner proves nothing.
///
/// The owner's 2026-12-06 rule: a step's declaration is the workflow author's claim; only a
/// runner invocation turns it into executed evidence. A succeeded in-process `cards.get` step
/// that declares the scenario is refused at close instead of counting as executed — and the
/// same declaration with a succeeded runner attempt behind it derives the evidence.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_declared_step_without_a_runner_invocation_proves_nothing() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, ONE_SCENARIO, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["one-spec-per-card"]).await;
    let _step = record_step(
        &pg,
        &seeded,
        &run,
        "one-spec-per-card",
        "cards.get",
        json!({"ok": true}),
    )
    .await;

    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a declaration without a runner invocation proves nothing");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains("one-spec-per-card"),
        "the refusal names the scenario: {}",
        refused.detail
    );

    // The same declaration with a runner attempt behind it derives the evidence.
    let _runner = record_runner_step(&pg, &seeded, &run, "one-spec-per-card").await;
    let gate = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect("a runner-backed declaration derives the evidence");
    assert_eq!(gate.status, 200, "{}", gate.body);
}

/// @verify=bdd-evidence-runner-required — a step that names a job some other action returned
/// proves nothing: only the scenario executor's own runner attempt is evidence. The publish job
/// here really succeeded; the step that references it dispatched nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_referenced_job_outside_the_scenario_executor_proves_nothing() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, ONE_SCENARIO, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["one-spec-per-card"]).await;
    let _step = record_referenced_job_step(&pg, &seeded, &run, "one-spec-per-card").await;

    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a referenced job is not a dispatch by the scenario executor");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains("one-spec-per-card"),
        "the refusal names the scenario: {}",
        refused.detail
    );
}
