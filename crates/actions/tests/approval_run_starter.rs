//! ADR 0043 / status overview 2026-12-27 C1 (conveyor#4371 Batch B finding 3): a delivery run
//! records who started it (`run.started_by`), and the person who started it cannot decide either
//! delivery gate the delivery executor opens on it.
//!
//! The executor opens `development_projects.review` and `development_projects.merge_gate` as
//! run-scoped `development` approvals with `requested_by` set to its own agent actor, so the
//! requester exclusion names no human. The starter exclusion lives in the one decision writer
//! (`store::approval::record_decision_tx`) and refuses with `gate_decider_is_starter`, after the
//! existing implementer and requester rules.
//!
//! `cargo test -p conveyor-actions --test integration approval_run_starter`.

use crate::support;

use conveyor_actions::{ActionError, Authority, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::{RunStatus, TenantId};
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

/// A request as an admin caller (holds `approvals:write`) in the engine's lane.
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
        authority: Authority::Internal,
        request_id: Some(format!("rid-approval-run-starter-{action}")),
        trace_id: Some("trace-approval-run-starter".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn call(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        tenant,
        request(actor, action, input),
    )
    .await
}

/// One running run on a fresh project, optionally started by `starter` (as `runs.create`
/// records it through `set_run_started_by_tx`).
async fn started_run(pg: &support::Pg, seeded: &support::Seeded, starter: Option<Uuid>) -> Uuid {
    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the run");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'Starter gate project') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("STARTER-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let run = store::run::insert_run_tx(
        &mut tx,
        seeded.tenant,
        &store::run::NewRun::new(project, None),
    )
    .await
    .expect("insert the run");
    if let Some(starter) = starter {
        store::run::set_run_started_by_tx(&mut tx, seeded.tenant, run.id, starter)
            .await
            .expect("record the run's starter");
    }
    store::run::transition_run_tx(&mut tx, seeded.tenant, run.id, RunStatus::Running)
        .await
        .expect("the run is running");
    tx.commit().await.expect("commit the run");
    run.id
}

/// Open one delivery gate on `run` exactly as the delivery executor does: a run-scoped
/// `development` approval whose requester is a machine actor, never a person.
async fn open_delivery_gate(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: Uuid,
    gate: &str,
    requester: Uuid,
) -> Uuid {
    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the gate");
    let approval = store::approval::open_gate_with_meta_tx(
        &mut tx,
        seeded.tenant,
        run,
        gate,
        "development",
        1,
        None,
        Some(requester),
        json!({"run_id": run.to_string()}),
    )
    .await
    .expect("open the delivery gate");
    tx.commit().await.expect("commit the gate");
    approval.id
}

/// The gate's stored status and how many decision rows it carries.
async fn gate_state(
    pg: &support::Pg,
    seeded: &support::Seeded,
    approval_id: Uuid,
) -> (String, i64) {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the gate read");
    let status: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(approval_id)
        .fetch_one(&mut *tx)
        .await
        .expect("read the gate");
    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
            .bind(approval_id)
            .fetch_one(&mut *tx)
            .await
            .expect("count the decisions");
    tx.commit().await.expect("commit");
    (status, decisions)
}

/// (a) and (b): the run's starter is refused on BOTH delivery gates with the typed code and
/// writes nothing, while a distinct human decides each gate and the run advances.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_run_starter_cannot_decide_either_delivery_gate() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    // The executor's own agent actor is the requester: a distinct principal, so the requester
    // rule cannot be what refuses the starter.
    let requester = support::reviewer_two_id(&pg).await;

    // Alice started the run (the `runs.create` actor).
    let run = started_run(&pg, &seeded, Some(seeded.user_id)).await;
    let review =
        open_delivery_gate(&pg, &seeded, run, "development_projects.review", requester).await;

    // The starter cannot decide the review gate: typed refusal, gate still pending, no row.
    let refused = call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "approvals.decide",
        json!({"approval_id": review, "decision": "approve"}),
    )
    .await
    .expect_err("the run's starter cannot decide the review gate");
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "gate_decider_is_starter");
    assert_eq!(
        gate_state(&pg, &seeded, review).await,
        ("pending".to_owned(), 0),
        "a refused decision writes no decision row and keeps the gate pending"
    );

    // A different human still decides it, and the approval settles the run for the next gate.
    let approved = call(
        &pg,
        seeded.tenant,
        reviewer,
        "approvals.decide",
        json!({"approval_id": review, "decision": "approve"}),
    )
    .await
    .expect("a distinct human decides the review gate");
    assert_eq!(approved.body["output"]["status"], json!("approved"));

    // The executor parks the settled run on the merge gate; the same starter exclusion holds.
    let merge = open_delivery_gate(
        &pg,
        &seeded,
        run,
        "development_projects.merge_gate",
        requester,
    )
    .await;
    let refused = call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "approvals.decide",
        json!({"approval_id": merge, "decision": "approve"}),
    )
    .await
    .expect_err("the run's starter cannot decide the merge gate");
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "gate_decider_is_starter");
    assert_eq!(
        gate_state(&pg, &seeded, merge).await,
        ("pending".to_owned(), 0),
        "a refused merge decision writes no decision row and keeps the gate pending"
    );

    let approved = call(
        &pg,
        seeded.tenant,
        reviewer,
        "approvals.decide",
        json!({"approval_id": merge, "decision": "approve"}),
    )
    .await
    .expect("a distinct human decides the merge gate");
    assert_eq!(approved.body["output"]["status"], json!("approved"));
    assert_eq!(
        gate_state(&pg, &seeded, merge).await,
        ("approved".to_owned(), 1)
    );
}

/// (c): a delivery gate on a run that records no starter (a pre-0338 row or a run path that
/// names no person) keeps the existing rules — a distinct human decides it as before.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_without_a_recorded_starter_keeps_the_existing_decision_rule() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let requester = support::reviewer_two_id(&pg).await;

    let run = started_run(&pg, &seeded, None).await;
    let gate =
        open_delivery_gate(&pg, &seeded, run, "development_projects.review", requester).await;

    let approved = call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "approvals.decide",
        json!({"approval_id": gate, "decision": "approve"}),
    )
    .await
    .expect("a human decides a gate whose run records no starter");
    assert_eq!(approved.body["output"]["status"], json!("approved"));
    assert_eq!(
        gate_state(&pg, &seeded, gate).await,
        ("approved".to_owned(), 1)
    );
}
