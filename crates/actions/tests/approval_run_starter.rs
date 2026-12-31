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
//! Second review round: the meeting path cannot decide a run-scoped development gate at all —
//! the meeting writer refuses every row on it and `meetings.close_item` refuses the item (the
//! meeting route lets a human record a position for any participant, so a seat exclusion was
//! not a separation); `approvals.decide` is the only door, and deciding an escalation of the
//! gate settles nothing. A nil/service actor records the documented `SYSTEM_STARTER` sentinel
//! rather than a silent NULL; D77's sole-holder waiver admits the tenant's sole human member on
//! the delivery gate; and `runs.create` / `cards.assign` are proven to record the acting user as
//! the run's starter.
//!
//! `cargo test -p conveyor-actions --test integration approval_run_starter`.

use crate::support;

use conveyor_actions::{
    ActionError, Authority, InvokeOutcome, InvokeRequest, Precondition, invoke, registry,
};
use conveyor_auth::Role;
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_domain::{RunStatus, TenantId};
use conveyor_store as store;
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx,
    job_create_tx, job_release_publish_tx,
};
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

/// The agenda item's stored outcome (`None` while the item is open).
async fn item_outcome(
    pg: &support::Pg,
    seeded: &support::Seeded,
    agenda_item_id: Uuid,
) -> Option<String> {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the item read");
    let outcome: Option<String> = sqlx::query_scalar(
        "SELECT outcome FROM meeting_agenda_item WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(agenda_item_id)
    .fetch_one(&mut *tx)
    .await
    .expect("read the agenda item outcome");
    tx.commit().await.expect("commit");
    outcome
}

/// The run's stored status.
async fn run_status(pg: &support::Pg, seeded: &support::Seeded, run: Uuid) -> String {
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the run read");
    let status: String =
        sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(run)
            .fetch_one(&mut *tx)
            .await
            .expect("read the run status");
    tx.commit().await.expect("commit");
    status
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

/// D77 (owner decision 2026-12-01, SPEC_V2 §5.4 / §2906): a tenant with exactly one active human
/// member may record `self_approval = allowed` on the development review/merge gate, and that
/// human may then decide it — the sole-holder waiver admits the starter exclusion too, and the
/// decision records `sole_holder_waiver: true` in `via`. The waiver is inert once a second human
/// joins, and the starter exclusion then refuses again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_sole_holder_starter_decides_the_delivery_gate_under_d77() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let requester = support::reviewer_two_id(&pg).await;
    // D77: exactly one active human member — Alice.
    sqlx::query("DELETE FROM membership WHERE tenant_id = $1 AND user_id <> $2")
        .bind(seeded.tenant_id)
        .bind(seeded.user_id)
        .execute(&pg.super_pool)
        .await
        .expect("prune the tenant to its sole human member");
    for gate in [
        "development_projects.review",
        "development_projects.merge_gate",
    ] {
        call(
            &pg,
            seeded.tenant,
            seeded.user_id,
            "approval_policies.set",
            json!({
                "action": gate,
                "approval": "required",
                "self_approval": "allowed",
            }),
        )
        .await
        .unwrap_or_else(|error| {
            panic!(
                "the sole human records the waiver for {gate}: {}",
                error.detail
            )
        });
    }

    let run = started_run(&pg, &seeded, Some(seeded.user_id)).await;
    let review =
        open_delivery_gate(&pg, &seeded, run, "development_projects.review", requester).await;
    let decided = call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "approvals.decide",
        json!({"approval_id": review, "decision": "approve"}),
    )
    .await
    .expect("the sole holder decides the review gate on the run they started");
    assert_eq!(decided.body["output"]["status"], json!("approved"));

    // The waiver is recorded on the decision row itself.
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the decision read");
    let via: Option<Value> = sqlx::query_scalar(
        "SELECT via FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(review)
    .fetch_one(&mut *tx)
    .await
    .expect("the decision's via");
    tx.commit().await.expect("commit");
    assert_eq!(
        via.expect("a via document")["sole_holder_waiver"],
        json!(true),
        "D77 records `sole_holder_waiver: true` in via"
    );

    // A second human joins: the stored waiver is inert and the starter is refused again.
    let reviewer = support::reviewer_id(&pg).await;
    let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the membership");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(seeded.tenant_id)
    .bind(reviewer)
    .execute(&mut *tx)
    .await
    .expect("re-add the second human");
    tx.commit().await.expect("commit");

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
    .expect_err("the starter is refused once a second human joins");
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "gate_decider_is_starter");
    assert_eq!(
        gate_state(&pg, &seeded, merge).await,
        ("pending".to_owned(), 0)
    );
}

/// Finding 4: a nil actor (the system itself, e.g. `wip.pull`'s delivery admission) records the
/// documented `SYSTEM_STARTER` sentinel explicitly rather than leaving a silent NULL, and a
/// system-started run has no person to exclude — a human decides its delivery gate as before.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_system_started_run_records_the_sentinel_and_keeps_the_existing_rule() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let requester = support::reviewer_two_id(&pg).await;

    let run = started_run(&pg, &seeded, Some(Uuid::nil())).await;
    assert_eq!(
        read_started_by(&pg, seeded.tenant, run).await,
        Some(store::run::SYSTEM_STARTER),
        "a nil actor is marked system-started, not left NULL"
    );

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
    .expect("a system-started run has no person to exclude");
    assert_eq!(approved.body["output"]["status"], json!("approved"));
    assert_eq!(
        gate_state(&pg, &seeded, gate).await,
        ("approved".to_owned(), 1)
    );
}

/// BLOCKER 2 (second review round, meeting route): a run-scoped development gate is decided
/// only through `approvals.decide`. The meeting route lets a human record a position for any
/// participant (a colleague's seat), so excluding the starter and the implementer seat-by-seat
/// was not a separation: the meeting refuses the gate for every seat, including an independent
/// one, and the gate stays pending.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_meeting_cannot_decide_a_delivery_gate_for_any_seat() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the dev catalogue seed");
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the production catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let (project, _board, lane) = create_delivery_project(&pg, &seeded).await;
    let implementer = support::reviewer_id(&pg).await;
    let requester = support::reviewer_two_id(&pg).await;
    let independent: Uuid = {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO app_user (oidc_subject, email, display_name)
             VALUES ('dev:independent', 'independent@dev.invalid', 'Independent')
             ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
             DO UPDATE SET display_name = excluded.display_name
             RETURNING id",
        )
        .fetch_one(&pg.owner)
        .await
        .expect("the independent member");
        let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scope the membership");
        sqlx::query(
            "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
             ON CONFLICT (tenant_id, user_id) DO NOTHING",
        )
        .bind(seeded.tenant_id)
        .bind(id)
        .execute(&mut *tx)
        .await
        .expect("insert the independent membership");
        tx.commit().await.expect("commit");
        id
    };

    // The development project whose implementing principal is `implementer`.
    let dev: Uuid = {
        let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the development project");
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO development_project
                 (tenant_id, project_id, repo, lane, implementer_id, acceptance_command)
             VALUES ($1, $2, 'acme/starter', 'lane/starter', $3, 'true')
             RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(project)
        .bind(implementer)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the development project");
        tx.commit().await.expect("commit");
        id
    };

    // A live meeting with a majority rule and no evidence floor.
    let scheduled = call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "meetings.schedule",
        json!({
            "title": format!("Starter meeting {}", Uuid::now_v7().simple()),
            "list_id": lane,
            "meeting_type_key": "starter_board",
            "convener_kind": "app_user",
            "convener_id": seeded.user_id,
            "policy": {
                "name": "Starter board",
                "decision_rule": "majority",
                "quorum": 1,
                "agenda_sources": [],
                "required_participation": [],
                "evidence_minimum": 0,
            },
        }),
    )
    .await
    .expect("meetings.schedule");
    let meeting_id = uuid_of(&scheduled.body["output"], "id");
    call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "meetings.open",
        json!({"meeting_id": meeting_id}),
    )
    .await
    .expect("meetings.open");

    // Gate A: starter and implementer are the only seats — the meeting is refused outright.
    let run_a = started_run(&pg, &seeded, Some(seeded.user_id)).await;
    let gate_a = open_delivery_gate_with_dev(
        &pg,
        &seeded,
        run_a,
        "development_projects.review",
        requester,
        dev,
    )
    .await;
    // The agenda itself refuses the development gate: the meeting can never decide it.
    let refused_add_a = call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "meetings.agenda_add",
        json!({
            "meeting_id": meeting_id,
            "resolved_kind": "approval",
            "resolved_id": gate_a,
            "evidence_refs": [],
        }),
    )
    .await
    .expect_err("meetings.agenda_add refuses a development gate");
    assert_eq!(refused_add_a.status, 422, "{}", refused_add_a.detail);
    assert_eq!(refused_add_a.code, "development_gate_meeting_unsupported");
    // Put the gate on the agenda directly (bypassing agenda_add) so the close itself is proven
    // to refuse every seat.
    let item_a: Uuid = sqlx::query_scalar(
        "INSERT INTO meeting_agenda_item
             (tenant_id, meeting_id, sequence, resolved_kind, resolved_id, evidence_refs)
         VALUES ($1, $2, 1, 'approval', $3, '[]'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(meeting_id)
    .bind(gate_a)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the agenda item directly");
    for participant in [seeded.user_id, implementer] {
        seat_approves(&pg, &seeded, meeting_id, item_a, participant).await;
    }

    // The writer itself refuses every meeting decision row on a run-scoped development gate,
    // whoever the seat names — the starter, the implementer, and an independent member.
    let via = json!({"surface": "meeting", "channel": "web", "meeting_id": meeting_id.to_string()});
    for participant in [seeded.user_id, implementer, independent] {
        let rows = [store::approval::MeetingDecisionRow {
            approver_id: Some(participant),
            job_binding_id: None,
            participant_kind: "human",
            decision: "approve",
            note: "refused by the meeting writer",
            via: &via,
            decided_by_kind: "human",
        }];
        let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the meeting writer");
        let refused = store::approval::record_meeting_decisions_tx(
            &mut tx,
            seeded.tenant,
            gate_a,
            &rows,
            true,
        )
        .await
        .expect_err("the meeting writer refuses a run-scoped development gate");
        assert!(
            matches!(
                refused,
                store::ApprovalStoreError::DevelopmentGateMeetingUnsupported
            ),
            "unexpected refusal for {participant}: {refused}"
        );
        let _ = tx.rollback().await;
    }

    // The meeting's own close is refused, and the gate stays pending with no decision row.
    let closed_a = call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "meetings.close_item",
        json!({"meeting_id": meeting_id, "agenda_item_id": item_a}),
    )
    .await
    .expect_err("the meeting cannot close a delivery gate");
    assert_eq!(closed_a.status, 422, "{}", closed_a.detail);
    assert_eq!(closed_a.code, "development_gate_meeting_unsupported");
    assert_eq!(
        gate_state(&pg, &seeded, gate_a).await,
        ("pending".to_owned(), 0),
        "the refused close writes no decision row and the gate stays pending"
    );
    assert_eq!(
        item_outcome(&pg, &seeded, item_a).await,
        None,
        "the refused close leaves the agenda item open"
    );

    // Gate B: an independent seat is present too — the meeting door stays closed for it as well.
    let run_b = started_run(&pg, &seeded, Some(seeded.user_id)).await;
    let gate_b = open_delivery_gate_with_dev(
        &pg,
        &seeded,
        run_b,
        "development_projects.review",
        requester,
        dev,
    )
    .await;
    let refused_add_b = call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "meetings.agenda_add",
        json!({
            "meeting_id": meeting_id,
            "resolved_kind": "approval",
            "resolved_id": gate_b,
            "evidence_refs": [],
        }),
    )
    .await
    .expect_err("meetings.agenda_add refuses a development gate");
    assert_eq!(refused_add_b.status, 422, "{}", refused_add_b.detail);
    assert_eq!(refused_add_b.code, "development_gate_meeting_unsupported");
    let item_b: Uuid = sqlx::query_scalar(
        "INSERT INTO meeting_agenda_item
             (tenant_id, meeting_id, sequence, resolved_kind, resolved_id, evidence_refs)
         VALUES ($1, $2, 2, 'approval', $3, '[]'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(meeting_id)
    .bind(gate_b)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the agenda item directly");
    for participant in [seeded.user_id, implementer, independent] {
        seat_approves(&pg, &seeded, meeting_id, item_b, participant).await;
    }
    let closed_b = call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "meetings.close_item",
        json!({"meeting_id": meeting_id, "agenda_item_id": item_b}),
    )
    .await
    .expect_err("an independent seat does not open the meeting door");
    assert_eq!(closed_b.status, 422, "{}", closed_b.detail);
    assert_eq!(closed_b.code, "development_gate_meeting_unsupported");
    assert_eq!(
        gate_state(&pg, &seeded, gate_b).await,
        ("pending".to_owned(), 0),
        "an independent seat leaves the gate pending: the meeting writes no decision"
    );
    assert_eq!(
        item_outcome(&pg, &seeded, item_b).await,
        None,
        "the refused close leaves the agenda item open"
    );

    // `approvals.decide` is the one door: a distinct human decides the gate and only then does
    // the gate resolve and carry a decision row.
    let approved = call(
        &pg,
        seeded.tenant,
        independent,
        "approvals.decide",
        json!({"approval_id": gate_b, "decision": "approve"}),
    )
    .await
    .expect("a distinct human decides the gate through approvals.decide");
    assert_eq!(approved.body["output"]["status"], json!("approved"));
    assert_eq!(
        gate_state(&pg, &seeded, gate_b).await,
        ("approved".to_owned(), 1)
    );
}

/// @verify=MEETSEAT.5 — a project-scoped development gate (no `run_id`) cannot be decided in a
/// meeting either: the meeting route is closed for every development gate, and the implementer
/// cannot vote it through.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_scoped_development_gate_cannot_be_decided_in_a_meeting() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the dev catalogue seed");
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the production catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let (project, _board, lane) = create_delivery_project(&pg, &seeded).await;
    let implementer = support::reviewer_id(&pg).await;

    // The development project whose implementing principal is `implementer`.
    let dev: Uuid = {
        let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the development project");
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO development_project
                 (tenant_id, project_id, repo, lane, implementer_id, acceptance_command)
             VALUES ($1, $2, 'acme/starter', 'lane/starter', $3, 'true')
             RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(project)
        .bind(implementer)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the development project");
        tx.commit().await.expect("commit");
        id
    };

    // A project-scoped development gate: kind = 'development', run_id NULL.
    let gate: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta,
             requested_by)
         VALUES ($1, 'development_projects.review', 'development', 'pending', 1, $2, $3)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(json!({"development_project_id": dev.to_string()}))
    .bind(implementer)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the project-scoped development gate");

    // A live meeting with a majority rule and no evidence floor.
    let scheduled = call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "meetings.schedule",
        json!({
            "title": format!("Starter meeting {}", Uuid::now_v7().simple()),
            "list_id": lane,
            "meeting_type_key": "starter_board",
            "convener_kind": "app_user",
            "convener_id": seeded.user_id,
            "policy": {
                "name": "Starter board",
                "decision_rule": "majority",
                "quorum": 1,
                "agenda_sources": [],
                "required_participation": [],
                "evidence_minimum": 0,
            },
        }),
    )
    .await
    .expect("meetings.schedule");
    let meeting_id = uuid_of(&scheduled.body["output"], "id");
    call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "meetings.open",
        json!({"meeting_id": meeting_id}),
    )
    .await
    .expect("meetings.open");

    // The agenda refuses the project-scoped development gate too.
    let refused_add = call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "meetings.agenda_add",
        json!({
            "meeting_id": meeting_id,
            "resolved_kind": "approval",
            "resolved_id": gate,
            "evidence_refs": [],
        }),
    )
    .await
    .expect_err("meetings.agenda_add refuses a project-scoped development gate");
    assert_eq!(refused_add.status, 422, "{}", refused_add.detail);
    assert_eq!(refused_add.code, "development_gate_meeting_unsupported");

    // Put the gate on the agenda directly so the close itself is proven to refuse every seat.
    let item: Uuid = sqlx::query_scalar(
        "INSERT INTO meeting_agenda_item
             (tenant_id, meeting_id, sequence, resolved_kind, resolved_id, evidence_refs)
         VALUES ($1, $2, 1, 'approval', $3, '[]'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(meeting_id)
    .bind(gate)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the agenda item directly");
    for participant in [seeded.user_id, implementer] {
        seat_approves(&pg, &seeded, meeting_id, item, participant).await;
    }

    // The meeting writer refuses every decision row on the project-scoped gate as well.
    let via = json!({"surface": "meeting", "channel": "web", "meeting_id": meeting_id.to_string()});
    for participant in [seeded.user_id, implementer] {
        let rows = [store::approval::MeetingDecisionRow {
            approver_id: Some(participant),
            job_binding_id: None,
            participant_kind: "human",
            decision: "approve",
            note: "refused by the meeting writer",
            via: &via,
            decided_by_kind: "human",
        }];
        let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the meeting writer");
        let refused =
            store::approval::record_meeting_decisions_tx(&mut tx, seeded.tenant, gate, &rows, true)
                .await
                .expect_err("the meeting writer refuses a project-scoped development gate");
        assert!(
            matches!(
                refused,
                store::ApprovalStoreError::DevelopmentGateMeetingUnsupported
            ),
            "unexpected refusal for {participant}: {refused}"
        );
        let _ = tx.rollback().await;
    }

    // The meeting's own close is refused, and the gate stays pending with no decision row.
    let closed = call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "meetings.close_item",
        json!({"meeting_id": meeting_id, "agenda_item_id": item}),
    )
    .await
    .expect_err("the meeting cannot close a project-scoped development gate");
    assert_eq!(closed.status, 422, "{}", closed.detail);
    assert_eq!(closed.code, "development_gate_meeting_unsupported");
    assert_eq!(
        gate_state(&pg, &seeded, gate).await,
        ("pending".to_owned(), 0),
        "the refused close writes no decision row and the gate stays pending"
    );
    assert_eq!(
        item_outcome(&pg, &seeded, item).await,
        None,
        "the refused close leaves the agenda item open"
    );
}

/// Deciding an escalation of a delivery gate leaves the delivery run waiting: the escalation
/// mirrors the source's run but is a separate gate, and its decision settles nothing — the
/// source gate's own decision through `approvals.decide` is what resolves the run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn deciding_an_escalation_leaves_the_delivery_run_waiting() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let reviewer = support::reviewer_id(&pg).await;
    let requester = support::reviewer_two_id(&pg).await;

    let run = started_run(&pg, &seeded, Some(seeded.user_id)).await;
    // `open_delivery_gate` parks the running run on the gate itself (`open_gate_with_meta_tx`
    // transitions running → waiting_approval), as the delivery executor does when it opens one.
    let gate =
        open_delivery_gate(&pg, &seeded, run, "development_projects.review", requester).await;

    // Escalate the pending delivery gate: a new pending escalation row mirrors the run.
    let escalated = call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "approvals.escalate",
        json!({"approval_id": gate, "reason": "no answer in 24 hours"}),
    )
    .await
    .expect("escalate the delivery gate");
    let escalation = uuid_of(&escalated.body["output"], "id");
    assert_eq!(escalated.body["output"]["kind"], json!("escalation"));
    assert_eq!(
        escalated.body["output"]["run_id"],
        json!(run.to_string()),
        "the escalation mirrors the source's run"
    );
    assert_eq!(run_status(&pg, &seeded, run).await, "waiting_approval");

    // Approving the escalation settles nothing: the run stays waiting on the source gate.
    let approved = call(
        &pg,
        seeded.tenant,
        reviewer,
        "approvals.decide",
        json!({"approval_id": escalation, "decision": "approve"}),
    )
    .await
    .expect("decide the escalation");
    assert_eq!(approved.body["output"]["status"], json!("approved"));
    assert_eq!(
        run_status(&pg, &seeded, run).await,
        "waiting_approval",
        "an approved escalation does not resume the delivery run"
    );
    assert_eq!(
        gate_state(&pg, &seeded, gate).await,
        ("pending".to_owned(), 0),
        "the source gate is untouched by the escalation's decision"
    );

    // Rejecting a second escalation does not cancel the run either.
    let escalated_again = call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "approvals.escalate",
        json!({"approval_id": gate, "reason": "still no answer"}),
    )
    .await
    .expect("escalate the delivery gate again");
    let second = uuid_of(&escalated_again.body["output"], "id");
    let rejected = call(
        &pg,
        seeded.tenant,
        reviewer,
        "approvals.decide",
        json!({"approval_id": second, "decision": "reject"}),
    )
    .await
    .expect("reject the escalation");
    assert_eq!(rejected.body["output"]["status"], json!("rejected"));
    assert_eq!(
        run_status(&pg, &seeded, run).await,
        "waiting_approval",
        "a rejected escalation does not cancel the delivery run"
    );
    assert_eq!(
        gate_state(&pg, &seeded, gate).await,
        ("pending".to_owned(), 0)
    );

    // The source gate is the only door: a distinct human decides it and the run resumes.
    let decided = call(
        &pg,
        seeded.tenant,
        reviewer,
        "approvals.decide",
        json!({"approval_id": gate, "decision": "approve"}),
    )
    .await
    .expect("decide the source delivery gate");
    assert_eq!(decided.body["output"]["status"], json!("approved"));
    assert_eq!(run_status(&pg, &seeded, run).await, "running");
}

/// Finding 8: `runs.create` records the acting user as `run.started_by`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn runs_create_records_the_acting_user_as_the_run_starter() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let (_project, board, lane) = create_delivery_project(&pg, &seeded).await;
    let card = create_card(&pg, &seeded, board, lane).await;

    let created = call(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "runs.create",
        json!({"card_id": card}),
    )
    .await
    .expect("runs.create as the acting user");
    let run = uuid_of(&created.body["output"], "id");
    assert_eq!(
        read_started_by(&pg, seeded.tenant, run).await,
        Some(seeded.user_id),
        "runs.create records the acting user as the run's starter"
    );
}

/// Finding 8: a nil/service actor (the system) records the documented system sentinel, not NULL.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn runs_create_as_a_nil_service_actor_records_the_system_starter() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let (_project, board, lane) = create_delivery_project(&pg, &seeded).await;
    let card = create_card(&pg, &seeded, board, lane).await;

    let mut service = request(seeded.user_id, "runs.create", json!({"card_id": card}));
    service.actor_id = Uuid::nil();
    service.actor_kind = "service".to_owned();
    service.role = Role::KataExecutor;
    let created = invoke(&pg.runtime, registry(), seeded.tenant, service)
        .await
        .expect("runs.create as the system actor");
    let run = uuid_of(&created.body["output"], "id");
    assert_eq!(
        read_started_by(&pg, seeded.tenant, run).await,
        Some(store::run::SYSTEM_STARTER),
        "a nil/service actor records the system sentinel, not NULL"
    );
}

/// Finding 8: `cards.assign` records the acting user as `run.started_by`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cards_assign_records_the_acting_user_as_the_run_starter() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let (_project, board, lane) = create_delivery_project(&pg, &seeded).await;
    let (binding, _hash) = seed_binding(&pg, seeded.tenant, "starter-assign").await;
    let artifact = seed_artifact(&pg, seeded.tenant).await;
    let card = create_card(&pg, &seeded, board, lane).await;
    let version: i64 = {
        let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the card version");
        let version: i64 =
            sqlx::query_scalar("SELECT version FROM card WHERE tenant_id = $1 AND id = $2")
                .bind(seeded.tenant_id)
                .bind(card)
                .fetch_one(&mut *tx)
                .await
                .expect("the card's version");
        tx.commit().await.expect("commit");
        version
    };

    let mut assign = request(
        seeded.user_id,
        "cards.assign",
        json!({
            "card_id": card,
            "job_binding_id": binding,
            "note": "The handoff note for the starter recording test.",
            "acceptance": ["the run records who started it"],
            "artifact_ids": [artifact],
        }),
    );
    assign.precondition = Some(Precondition::Version(version));
    let assigned = invoke(&pg.runtime, registry(), seeded.tenant, assign)
        .await
        .expect("cards.assign as the acting user");
    let run = uuid_of(&assigned.body["output"]["run"], "id");
    assert_eq!(
        read_started_by(&pg, seeded.tenant, run).await,
        Some(seeded.user_id),
        "cards.assign records the acting user as the run's starter"
    );
}

// ── helpers for the second review round ─────────────────────────────────────────────────

fn uuid_of(value: &Value, field: &str) -> Uuid {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .parse()
        .expect("a uuid")
}

/// `run.started_by` as stored (read as the runtime role in a tenant-scoped transaction).
async fn read_started_by(pg: &support::Pg, tenant: TenantId, run: Uuid) -> Option<Uuid> {
    let mut tx = store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the run starter read");
    let starter: Option<Uuid> =
        sqlx::query_scalar("SELECT started_by FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(run)
            .fetch_one(&mut *tx)
            .await
            .expect("read the run's starter");
    tx.commit().await.expect("commit");
    starter
}

/// One project created through the action, with its board and active lane.
async fn create_delivery_project(pg: &support::Pg, seeded: &support::Seeded) -> (Uuid, Uuid, Uuid) {
    let created = call(
        pg,
        seeded.tenant,
        seeded.user_id,
        "projects.create",
        json!({
            "title": format!("Starter workspace {}", Uuid::now_v7().simple()),
            "project_type_code": "delivery",
        }),
    )
    .await
    .expect("projects.create");
    let project = uuid_of(&created.body["output"], "id");
    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the board read");
    let board: Uuid = sqlx::query_scalar(
        "SELECT id FROM board WHERE tenant_id = $1 AND project_id = $2
          ORDER BY created_at, id LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&mut *tx)
    .await
    .expect("the project's board");
    let lane: Uuid = sqlx::query_scalar(
        "SELECT id FROM list WHERE tenant_id = $1 AND board_id = $2 AND kind = 'active'
          ORDER BY position, id LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(board)
    .fetch_one(&mut *tx)
    .await
    .expect("the board's active lane");
    tx.commit().await.expect("commit");
    (project, board, lane)
}

/// One card on the board's active lane.
async fn create_card(pg: &support::Pg, seeded: &support::Seeded, board: Uuid, lane: Uuid) -> Uuid {
    let created = call(
        pg,
        seeded.tenant,
        seeded.user_id,
        "cards.create",
        json!({
            "board_id": board,
            "list_id": lane,
            "name": format!("Starter card {}", Uuid::now_v7().simple()),
            "card_type_code": "feature",
        }),
    )
    .await
    .expect("cards.create");
    uuid_of(&created.body["output"], "id")
}

/// One active job binding on a fresh job/release (the same shape `card_handoff.rs` seeds).
async fn seed_binding(pg: &support::Pg, tenant: TenantId, key: &str) -> (Uuid, String) {
    let nonce = Uuid::now_v7().simple().to_string();
    let mut tx = store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope");
    let industry = industry_create_tx(
        &mut tx,
        tenant,
        &NewIndustry {
            key: format!("ind-{key}-{nonce}"),
            name: "Industry".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("industry");
    let department_name = format!("delivery-{nonce}");
    let department = store::actions::department_create(
        &mut tx,
        tenant,
        &store::actions::NewDepartment {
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
            job_key: format!("{}_{}", key.replace('-', "_"), nonce),
            industry_id: industry.id,
            family: "engineering".to_owned(),
            title: "Starter binding job".to_owned(),
            status: "active".to_owned(),
            definition: json!({"executor_kind": "internal_agent", "charter": "prove the starter"}),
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
         VALUES ($1, $2, 'Starter', 'active') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("cap.starter.{nonce}"))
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
    .bind(format!("starter_{nonce}"))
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
    (binding.id, binding.release_hash)
}

/// One architecture artefact in the tenant, an input a handoff can name.
async fn seed_artifact(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let mut tx = store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact
             (tenant_id, phase_code, plateau, artifact_kind, title)
         VALUES ($1, 'a', 'psa', 'catalog', $2)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("Starter artefact {}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("artefact");
    tx.commit().await.expect("commit");
    id
}

/// Open a run-scoped development gate whose meta names the development project (so the
/// implementer resolves for the meeting exclusion).
async fn open_delivery_gate_with_dev(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: Uuid,
    gate: &str,
    requester: Uuid,
    development_project_id: Uuid,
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
        json!({
            "run_id": run.to_string(),
            "development_project_id": development_project_id.to_string(),
        }),
    )
    .await
    .expect("open the delivery gate");
    tx.commit().await.expect("commit the gate");
    approval.id
}

/// Invite, accept and record an approve position for one human seat on one agenda item.
async fn seat_approves(
    pg: &support::Pg,
    seeded: &support::Seeded,
    meeting_id: Uuid,
    agenda_item_id: Uuid,
    participant: Uuid,
) {
    call(
        pg,
        seeded.tenant,
        seeded.user_id,
        "meetings.invite",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "app_user",
            "participant_id": participant,
            "seat": "member",
        }),
    )
    .await
    .expect("meetings.invite");
    // Each seat answers and votes for itself: the meeting refuses a member acting for another
    // participant (#4410).
    call(
        pg,
        seeded.tenant,
        participant,
        "meetings.respond",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "app_user",
            "participant_id": participant,
            "response": "accepted",
        }),
    )
    .await
    .expect("meetings.respond");
    call(
        pg,
        seeded.tenant,
        participant,
        "meetings.position",
        json!({
            "meeting_id": meeting_id,
            "agenda_item_id": agenda_item_id,
            "participant_kind": "app_user",
            "participant_id": participant,
            "stance": "approve",
            "surface": "web",
        }),
    )
    .await
    .expect("meetings.position");
}
