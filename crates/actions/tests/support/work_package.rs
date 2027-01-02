//! The work-package harness: a delivery card with a §5.8 spec, a run, steps and runner attempts.
//!
//! Shared by `work_package_dod.rs` (the close gate's own history) and `executor_binding.rs`
//! (conveyor#1693: which executor's attempt proves a scenario). A runner attempt is written with
//! the **instruction the dispatcher would have written** — `kind` plus `params.feature` /
//! `params.scenario` — because the close gate reads the instruction to decide whether the pod
//! ran exactly the scenario the step declares.

use conveyor_actions::{
    ActionError, Authority, InvokeOutcome, InvokeRequest, Precondition, invoke, registry,
};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Pg, Seeded};

const APP_KEY: &str = "conveyor-test";

pub fn request_with(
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

pub fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    request_with(actor, action, input, None)
}

pub async fn call(
    pg: &Pg,
    seeded: &Seeded,
    request: InvokeRequest,
) -> Result<InvokeOutcome, ActionError> {
    invoke(&pg.runtime, registry(), seeded.tenant, request).await
}

pub fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

pub fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

pub async fn fixture() -> (Pg, Seeded) {
    let pg = Pg::fresh().await;
    let seeded = super::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    (pg, seeded)
}

/// A delivery project, its board, and the `active` and `done` lanes.
pub async fn board_and_lanes(pg: &Pg, seeded: &Seeded) -> (String, String, String) {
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

pub async fn create_card_of_type(
    pg: &Pg,
    seeded: &Seeded,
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
    let version = output(&created.body)["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("the card has no version: {}", created.body));
    (card, version)
}

/// A `delivery` card type and the matrix row that lets it move `active → done`.
pub async fn seed_delivery_card_type(pg: &Pg, seeded: &Seeded) {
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

pub fn ready_dor() -> Value {
    json!({
        "independent": {"met": true, "evidence": "no blocked-by link"},
        "negotiable": {"met": true, "evidence": "outcome fixed; approach settled at delivery"},
        "valuable": {"met": true, "evidence": "the story's so-that names the benefit"},
        "estimable": {"met": true, "evidence": "baseline and every file are named"},
        "small": {"met": true, "evidence": "one work package, one run"},
        "testable": {"met": true, "evidence": "every scenario carries @verify"},
    })
}

pub async fn put_spec(
    pg: &Pg,
    seeded: &Seeded,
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
pub async fn run_to_success(pg: &Pg, seeded: &Seeded, card: &str, plan: &[&str]) -> String {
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
pub async fn request_scenario_gate(
    pg: &Pg,
    seeded: &Seeded,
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

/// Seed an active capability agent catalogue row and its principal for `key`.
///
/// The `card_done` close chain resolves a reviewer from the authoritative
/// `capability_agent`/`capability` catalogue, so a fixture must declare the role agent rather
/// than minting a name-shaped `app_user` alone.
pub async fn seed_role_agent(pg: &Pg, seeded: &Seeded, key: &str, capability_code: &str) -> Uuid {
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, $2, $2, 'active')
         ON CONFLICT (tenant_id, code) DO UPDATE SET label = EXCLUDED.label
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(capability_code)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the role capability row");
    sqlx::query(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, status, model_ref, prompt_ref, params,
              allowed_actions, max_iterations, timeout_secs, role)
         VALUES ($1, $2, $3, 'active', 'tier-medium', 'agent@1', '{}'::jsonb,
                 ARRAY['approvals.decide']::text[], 12, 300, 'tool_agent')
         ON CONFLICT (tenant_id, key) DO UPDATE
            SET capability_id = EXCLUDED.capability_id,
                status = 'active',
                model_ref = EXCLUDED.model_ref",
    )
    .bind(seeded.tenant_id)
    .bind(capability)
    .bind(key)
    .execute(&pg.super_pool)
    .await
    .expect("the role catalogue agent");
    let mut conn = pg.owner.acquire().await.expect("owner connection");
    conveyor_store::identity::ensure_agent_principal_tx(&mut conn, seeded.tenant, key)
        .await
        .expect("mint the role agent principal")
}

/// Mint (or find) the seeded `reviewer` catalogue agent and principal for the close chain.
pub async fn reviewer_agent_id(pg: &Pg, seeded: &Seeded) -> Uuid {
    seed_role_agent(pg, seeded, "reviewer", "testing").await
}

/// The approval/spec-evidence digest for one `card_done` gate, or `None` when its card has no
/// stored work-package spec.
pub async fn card_done_digest(pg: &Pg, seeded: &Seeded, gate: &str) -> Option<String> {
    let approval_id = Uuid::parse_str(gate).expect("approval id");
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the digest read");
    let basis =
        conveyor_store::approval::card_done_laya_basis_tx(&mut tx, seeded.tenant, approval_id)
            .await
            .expect("read the card_done basis");
    tx.commit().await.expect("commit the digest read");
    basis.map(|basis| basis.digest)
}

/// Record one digest-bound laya decision for `gate` through the ladder's own writer, with the
/// provenance the database requires (`action_invocation` for `laya.classify`, a laya config and
/// stable hashes). Panics for a gate whose card has no stored spec: there is nothing to decide on.
pub async fn seed_laya_decision(pg: &Pg, seeded: &Seeded, gate: &str, outcome: &str) {
    let approval_id = Uuid::parse_str(gate).expect("approval id");
    let outcome = match outcome {
        "accepted" => conveyor_domain::ladder::Outcome::Accepted,
        "refused" => conveyor_domain::ladder::Outcome::Refused,
        "escalated" => conveyor_domain::ladder::Outcome::Escalated,
        other => panic!("unknown laya outcome {other:?}"),
    };
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the laya fixture");
    let basis =
        conveyor_store::approval::card_done_laya_basis_tx(&mut tx, seeded.tenant, approval_id)
            .await
            .expect("read the card_done basis")
            .unwrap_or_else(|| panic!("gate {gate} is no card_done gate of a card with a spec"));
    let invocation: Uuid = sqlx::query_scalar(
        "INSERT INTO action_invocation
             (tenant_id, actor_id, action, input_hash, outcome, duration_ms)
         VALUES ($1, $2, 'laya.classify', $3, 'ok', 1)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .bind("a".repeat(64))
    .fetch_one(&mut *tx)
    .await
    .expect("the laya invocation witness");
    let laya_config: Uuid = sqlx::query_scalar(
        "INSERT INTO laya_inference_config (tenant_id, model_ref)
         VALUES ($1, 'jev-latest')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the laya config");
    conveyor_store::ladder::record_decision_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::ladder::NewDecision {
            kind: "card_done".to_owned(),
            rung: conveyor_domain::ladder::Rung::Laya,
            project_id: None,
            card_id: Some(basis.card_id),
            question: "Does this work package close?".to_owned(),
            answer: outcome.as_str().to_owned(),
            option_set_id: None,
            option_set_version: None,
            option_set_hash: None,
            option_refinement_hashes: Vec::new(),
            probabilities: json!({}),
            confidence: Some(0.95),
            input_hash: Some(basis.digest),
            policy_id: None,
            policy_version: Some(1),
            policy_refinement_id: None,
            refinement_version: None,
            laya_config_id: Some(laya_config),
            laya_config_version: Some(1),
            laya_invocation_id: Some(invocation),
            laya_request_hash: Some("fnv1a64:0000000000000000:0".to_owned()),
            laya_response_hash: Some("b".repeat(64)),
            actor_kind: "service".to_owned(),
            actor_id: Some(seeded.user_id),
            approval_id: None,
            latency_ms: Some(1),
            outcome,
            decided_at: Some(chrono::Utc::now()),
            meta: json!({ "gate": "card_done" }),
            options: Vec::new(),
        },
    )
    .await
    .expect("record the laya decision");
    tx.commit().await.expect("commit the laya fixture");
}

/// The independent reviewer agent's approve decision on a `card_done` gate, as it answers.
pub async fn decide_as_reviewer_agent(
    pg: &Pg,
    seeded: &Seeded,
    gate: &str,
) -> Result<InvokeOutcome, ActionError> {
    let agent = reviewer_agent_id(pg, seeded).await;
    call(
        pg,
        seeded,
        InvokeRequest {
            credential_alias: None,
            action: "approvals.decide".to_owned(),
            input: json!({
                "approval_id": gate,
                "decision": "approve",
                "note": "independent reviewer agent recommendation"
            }),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: agent,
            actor_kind: "agent".to_owned(),
            role: Role::Member,
            policy: Default::default(),
            authority: Authority::Channel(conveyor_auth::ChannelAuthority::new(
                "mcp",
                None,
                Default::default(),
            )),
            request_id: Some(format!("rid-reviewer-{}", Uuid::now_v7())),
            trace_id: Some("trace-dod".to_owned()),
            depth: 0,
            app_key: APP_KEY.to_owned(),
            usage: None,
        },
    )
    .await
}

/// A pending `card_done` gate written straight to the table, with an accepted laya decision: one
/// that was requested before a rule of today's writer existed.
pub async fn insert_pending_gate(pg: &Pg, seeded: &Seeded, card: &str, meta: Value) -> String {
    let gate: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, card_id, gate, kind, status, requested_by, meta)
         VALUES ($1, $2::uuid, 'card_done', 'card_dod', 'pending', $3, $4)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(card)
    .bind(seeded.user_id)
    .bind(meta)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the pending card_done gate");
    let gate = gate.to_string();
    seed_laya_decision(pg, seeded, &gate, "accepted").await;
    gate
}

/// Record an independent reviewer agent's approve decision on a `card_done` gate.
pub async fn approve_as_reviewer_agent(pg: &Pg, seeded: &Seeded, gate: &str) {
    let decided = decide_as_reviewer_agent(pg, seeded, gate)
        .await
        .expect("the reviewer agent decision runs");
    assert_eq!(decided.status, 200, "{}", decided.body);
    assert_eq!(
        output(&decided.body)["status"],
        "pending",
        "a reviewer agent recommendation does not close the gate: {}",
        decided.body
    );
}

/// Whether `card` is a §5.8 work package (`delivery` card type or a linked WBS work package).
pub async fn is_work_package(pg: &Pg, seeded: &Seeded, card: &str) -> bool {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the work-package read");
    let card_id = Uuid::parse_str(card).expect("card id");
    let result =
        conveyor_store::work_package_spec::is_work_package_card_tx(&mut tx, seeded.tenant, card_id)
            .await
            .expect("read whether the card is a work package");
    tx.commit().await.expect("commit");
    result
}

pub async fn approve(pg: &Pg, seeded: &Seeded, gate: &str) {
    // The work-package close chain: an accepted laya gate and one independent reviewer agent
    // precede the human approval. This helper serves the work-package fixture's gates; the
    // chain's own tests call the stages explicitly.
    let card_id: Option<Uuid> =
        sqlx::query_scalar("SELECT card_id FROM approval WHERE tenant_id = $1 AND id = $2::uuid")
            .bind(seeded.tenant_id)
            .bind(gate)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the gate's card");
    if let Some(card_id) = card_id {
        let card = card_id.to_string();
        if is_work_package(pg, seeded, &card).await {
            // A card without a stored spec has no basis to decide on.
            if card_done_digest(pg, seeded, gate).await.is_some() {
                seed_laya_decision(pg, seeded, gate, "accepted").await;
            }
            approve_as_reviewer_agent(pg, seeded, gate).await;
        }
    }
    let reviewer = super::reviewer_id(pg).await;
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

pub async fn move_to_done(
    pg: &Pg,
    seeded: &Seeded,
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

pub const ONE_SCENARIO: &str = "Feature: the spec\n  @verify=P2-one\n  Scenario: one spec per card\n    Given a card\n    When the spec is written\n    Then one row exists\n";

pub const TWO_SCENARIOS: &str = "Feature: the work package\n\n  @verify=V1\n  Scenario: the first part\n    Given a work package\n    When the first part is executed\n    Then the first scenario passes\n\n  @verify=V2\n  Scenario: the second part\n    Given a work package\n    When the second part is executed\n    Then the second scenario passes\n";

pub const ONE_OF_TWO: &str = "Feature: the work package\n\n  @verify=V1\n  Scenario: the first part\n    Given a work package\n    When the first part is executed\n    Then the first scenario passes\n";

/// The scenarios of the card's stored spec, through the same validator the actions use.
pub async fn stored_scenarios(
    pg: &Pg,
    seeded: &Seeded,
    card: &str,
) -> Vec<conveyor_domain::work_package_spec::Scenario> {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let spec = conveyor_store::work_package_spec::get_tx(
        &mut tx,
        seeded.tenant,
        Uuid::parse_str(card).expect("card id"),
    )
    .await
    .expect("read the stored spec")
    .expect("the card has a work-package spec");
    conveyor_domain::work_package_spec::validate(
        &conveyor_domain::work_package_spec::WorkPackageSpecIn {
            story_persona: spec.story_persona,
            story_action: spec.story_action,
            story_benefit: spec.story_benefit,
            feature: spec.feature,
            dor: spec.dor,
        },
    )
    .expect("the stored spec validates")
}

/// The `params` the media producer sends for one scenario of one card: the selected feature as
/// its own plain document, the scenario's own name, and the card that dispatched it
/// (conveyor#1693's binding).
pub async fn scenario_params(pg: &Pg, seeded: &Seeded, card: &str, key: &str) -> Value {
    let scenarios = stored_scenarios(pg, seeded, card).await;
    let scenario = scenarios
        .iter()
        .find(|scenario| scenario.key == key)
        .unwrap_or_else(|| panic!("no scenario {key:?} in the stored spec"));
    json!({
        "feature": conveyor_domain::work_package_spec::selected_scenario_feature(scenario),
        "scenario": scenario.name,
        "card_id": card,
    })
}

/// The params for a card that carries exactly one scenario — the shape the foreign-card case
/// needs, where the test does not know the sibling card's key.
pub async fn single_scenario_params(pg: &Pg, seeded: &Seeded, card: &str) -> Value {
    let scenarios = stored_scenarios(pg, seeded, card).await;
    assert_eq!(
        scenarios.len(),
        1,
        "the card's spec has exactly one scenario"
    );
    json!({
        "feature": conveyor_domain::work_package_spec::selected_scenario_feature(&scenarios[0]),
        "scenario": scenarios[0].name,
        "card_id": card,
    })
}

/// The instruction the dispatcher writes for a bound attempt: the job kind and the params it
/// was told to run. The close gate reads exactly `kind` and `params` from it.
pub fn bound_instruction(job_id: Uuid, kind: &str, params: &Value) -> Value {
    json!({
        "schema": "runner/v1",
        "job_id": job_id.to_string(),
        "kind": kind,
        "attempt": 1,
        "params": params,
    })
}

/// Record one succeeded step on `run` through the store's own writers, so the run's plan guard
/// and the database CHECKs apply exactly as they do to a real execution.
pub async fn record_step(
    pg: &Pg,
    seeded: &Seeded,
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

/// A runner attempt whose instruction is exactly the binding the close gate judges, with the
/// given status and optional report artefact.
#[allow(clippy::too_many_arguments)]
pub async fn record_bound_runner_step(
    pg: &Pg,
    seeded: &Seeded,
    run: &str,
    key: &str,
    action: &str,
    kind: &str,
    params: Value,
    status: &str,
    report: Option<&str>,
) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let payload = json!({
        "params": params,
        "inputs": [],
        "outputs": match report {
            Some(name) => json!([{"name": name, "content_type": "application/json"}]),
            None => json!([]),
        },
    });
    let job_id = conveyor_store::jobs::enqueue_tx(
        &mut tx,
        seeded.tenant,
        kind,
        &Uuid::now_v7().to_string(),
        payload,
        None,
        2,
    )
    .await
    .expect("enqueue the runner job")
    .expect("a fresh job");
    tx.commit().await.expect("commit");
    let step = record_step(
        pg,
        seeded,
        run,
        key,
        action,
        json!({"job_id": job_id.to_string(), "kind": kind}),
    )
    .await;
    let instruction = bound_instruction(job_id, kind, &params);
    // An attempt with no result holds SQL NULL; the table refuses a JSON `null`.
    let result = report.map(|name| json!({"artefacts": [{"name": name}]}));
    sqlx::query(
        "INSERT INTO runner_run
             (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status,
              progress, result)
         VALUES ($1, $2, 1, 'executor', 'ns', 'job', $3, $4, '{}'::jsonb, $5)",
    )
    .bind(seeded.tenant_id)
    .bind(job_id)
    .bind(instruction)
    .bind(status)
    .bind(result)
    .execute(&pg.super_pool)
    .await
    .expect("the runner attempt");
    step
}

/// A succeeded step whose action dispatched a bound runner job the attempt verifies — the only
/// way a declaration becomes evidence (owner rulings 2026-12-06 and 2026-12-30).
pub async fn record_runner_step(
    pg: &Pg,
    seeded: &Seeded,
    card: &str,
    run: &str,
    key: &str,
) -> Uuid {
    let params = scenario_params(pg, seeded, card, key).await;
    record_bound_runner_step(
        pg,
        seeded,
        run,
        key,
        conveyor_actions::media::RUN_GHERKIN,
        conveyor_actions::media::RUN_GHERKIN,
        params,
        "succeeded",
        Some(conveyor_actions::media::GHERKIN_REPORT),
    )
    .await
}

/// A succeeded step that merely *names* a runner job some other action returned: `publish.status`
/// returns a real job id without dispatching one, so the scenario executor's registry is what
/// refuses it.
pub async fn record_referenced_job_step(pg: &Pg, seeded: &Seeded, run: &str, key: &str) -> Uuid {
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
pub async fn approval_meta(
    pg: &Pg,
    seeded: &Seeded,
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
