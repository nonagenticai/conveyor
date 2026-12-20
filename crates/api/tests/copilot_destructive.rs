//! conveyor#284 + T7 #958 — a destructive proposal a person approves, and the cluster closure.
//!
//! Before #284 the proposal row carried `action` and `input` but no `target`, and the executor
//! replayed the sealed input with no `approval_id`. The gate that #282 put at the invoke
//! boundary therefore refused the very execution the approval had just permitted: a question
//! answered for nothing.
//!
//! The machinery is proved on `ops.mitigate`: it is a §6.5 dual-controlled destructive action
//! that stays an ordinary registry action. Both halves matter:
//!
//! * the proposal records the target the **same function** the gate will use computes, so the
//!   approval and the call agree by construction rather than by a caller copying a string;
//! * the executor binds **that** approval — an approval for another object is refused by the
//!   gate, never retried into the object the approver did not name.
//!
//! T7 (#958) closed the direct Kubernetes path: the nine cluster verbs are the `ops` toolkit's
//! operations, dispatched by the broker under a run's binding with the namespace taken from
//! that binding. So the copilot no longer offers one, and an older approved proposal for one
//! still refuses at execution with `403 internal_action` — a person's approval cannot reopen a
//! path the engine closed.

#[path = "copilot/mod.rs"]
mod copilot;

use serde_json::{Value, json};
use uuid::Uuid;

use conveyor_api::copilot::proposal::{Execution, execute};

/// The action every proposal test here proposes: destructive, declares an approval target, and
/// is still an ordinary action after #958.
const ACTION: &str = "ops.mitigate";

/// The inner write's input. The outer action's target composes this verb's own target.
fn scale_input(replicas: u32) -> Value {
    json!({"namespace": "conveyor", "deployment": "conveyor", "replicas": replicas})
}

/// An `ops.mitigate` input naming `incident` and the scale it would perform.
fn mitigation_input(incident: Uuid, replicas: u32) -> Value {
    json!({"incident_id": incident, "action": "ops.scale", "input": scale_input(replicas)})
}

/// The target the gate will compute for [`mitigation_input`].
fn mitigation_target(incident: Uuid, replicas: u32) -> String {
    // The destination's target carries its namespace: the binding supplies `conveyor`, and the
    // invoke boundary computes `incident/<id>/<namespace>/deployment/<name>/scale/<n>`.
    format!("incident/{incident}/conveyor/deployment/conveyor/scale/{replicas}")
}

/// Boot the copilot with an admin member, propose `ops.mitigate`, and return the proposal.
///
/// Returns `(running, pg, tenant, approval_id, turn_id, model, incident)` so a test can approve,
/// reject or execute the proposal it was given.
async fn propose_mitigation(
    replicas: u32,
) -> (
    copilot::support::Running,
    copilot::support::Pg,
    conveyor_domain::TenantId,
    Uuid,
    Uuid,
    copilot::Model,
    Uuid,
) {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    // `ops.mitigate` is `ops:write`, which only an admin holds. The copilot re-checks the
    // proposer's scopes at execute time, so the proposer must genuinely hold them.
    copilot::member(&pg, seeded.tenant_id, "ada", "admin").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    let token = "dev:ada";

    let incident = Uuid::now_v7();
    model.tool_call("ops_mitigate", mitigation_input(incident, replicas));
    let conversation = copilot::conversation(&running, token).await;
    let (status, body) = copilot::turn(&running, token, conversation, "mitigate it").await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["turn"]["meta"]["status"], "proposed", "{body}");
    let approval_id =
        Uuid::parse_str(body["proposal_id"].as_str().expect("a proposal id")).expect("uuid");
    let turn_id = Uuid::parse_str(body["turn"]["id"].as_str().expect("turn id")).expect("uuid");
    (
        running,
        pg,
        seeded.tenant,
        approval_id,
        turn_id,
        model,
        incident,
    )
}

/// The `meta.target` recorded on a gate.
async fn recorded_target(
    pg: &copilot::support::Pg,
    tenant: conveyor_domain::TenantId,
    id: Uuid,
) -> Option<String> {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the read");
    let target: Option<String> =
        sqlx::query_scalar("SELECT meta->>'target' FROM approval WHERE id = $1")
            .bind(id)
            .fetch_one(&mut *tx)
            .await
            .expect("read the gate");
    tx.commit().await.expect("commit");
    target
}

/// The quorum recorded on a gate.
async fn recorded_quorum(
    pg: &copilot::support::Pg,
    tenant: conveyor_domain::TenantId,
    id: Uuid,
) -> i64 {
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the read");
    let quorum: i64 =
        sqlx::query_scalar("SELECT required_decisions::bigint FROM approval WHERE id = $1")
            .bind(id)
            .fetch_one(&mut *tx)
            .await
            .expect("read the quorum");
    tx.commit().await.expect("commit");
    quorum
}

/// Approve a proposal at the policy floor: with no policy row the gate opens at one decision
/// (owner ruling 2026-12-04), so the one distinct reviewer resolves it. A second decision on the
/// now-approved gate is refused `409 not_pending` — that is the gate's real policy, and it is not
/// the subject of the test below.
async fn approve(running: &copilot::support::Running, approval_id: Uuid) {
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            copilot::support::REVIEWER,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.decide: {decided}");
}

/// P1.1 — the proposal records the target its gate will compare against, at the policy floor.
// @verify DUAL.P2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_ops_proposal_opens_at_the_policy_floor() {
    let (_running, pg, tenant, approval_id, _turn, _model, incident) = propose_mitigation(3).await;
    assert_eq!(
        recorded_target(&pg, tenant, approval_id).await.as_deref(),
        Some(mitigation_target(incident, 3).as_str()),
        "the proposal must carry the target the invoke boundary will compute"
    );
    assert_eq!(
        recorded_quorum(&pg, tenant, approval_id).await,
        1,
        "with no policy row the proposal opens at one decision (owner ruling 2026-12-04)"
    );
}

/// P1.2 — a destructive input that yields no target is refused, not stored unfireable.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_proposal_without_a_target_is_refused() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    copilot::member(&pg, seeded.tenant_id, "ada", "admin").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    // "BAD" is a perfectly valid JSON string, so it passes the input schema; what refuses it is
    // the target function, which requires a lowercase Kubernetes name. That is the P1.2 case:
    // the schema cannot catch it, and a stored gate would be unfireable.
    model.tool_call(
        "ops_mitigate",
        json!({"incident_id": Uuid::now_v7(), "action": "ops.scale",
               "input": {"namespace": "BAD", "deployment": "conveyor", "replicas": 3}}),
    );
    let conversation = copilot::conversation(&running, "dev:ada").await;
    let (status, body) = copilot::turn(&running, "dev:ada", conversation, "mitigate it").await;
    assert_ne!(
        status, 201,
        "an untargetable destructive proposal must be refused: {body}"
    );

    // And nothing was stored: no gate, so the turn did not leave a question behind either.
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the read");
    let gates: i64 = sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
        .bind(seeded.tenant.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .expect("count the gates");
    tx.commit().await.expect("commit");
    assert_eq!(gates, 0, "no approval row may survive a refused proposal");
}

/// P2.2 — a rejected proposal executes nothing and consumes nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rejected_proposal_executes_nothing() {
    let (running, pg, tenant, approval_id, _turn, _model, _incident) = propose_mitigation(3).await;

    let (status, decided) = running
        .invoke(
            "approvals.decide",
            copilot::support::REVIEWER,
            json!({"approval_id": approval_id, "decision": "reject"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.decide: {decided}");

    let outcome = execute(
        &running.state.pool,
        &running.state.config.app_key,
        tenant,
        approval_id,
    )
    .await
    .expect("execute returns a verdict, not an error");
    assert!(
        !matches!(outcome, Execution::Executed(_)),
        "a rejected proposal must not execute: {outcome:?}"
    );
    assert_eq!(copilot::invocations(&pg, tenant.as_uuid(), ACTION).await, 0);
}

/// P2.3 — an approval for another object cannot execute this one.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approval_for_another_object_cannot_execute() {
    let (running, pg, tenant, approval_id, _turn, _model, incident) = propose_mitigation(3).await;
    approve(&running, approval_id).await;

    // The approval is now APPROVED, and it names replicas 9 while the sealed input asks for 3.
    // That is what a gate that only checked "is it approved?" would miss.
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the tamper");
    sqlx::query(
        "UPDATE approval SET meta = jsonb_set(meta, '{target}', to_jsonb($2::text)) WHERE id = $1",
    )
    .bind(approval_id)
    .bind(mitigation_target(incident, 9))
    .execute(&mut *tx)
    .await
    .expect("retarget the approval");
    tx.commit().await.expect("commit");

    let error = execute(
        &running.state.pool,
        &running.state.config.app_key,
        tenant,
        approval_id,
    )
    .await
    .expect_err("an approval for another object must refuse the execution");
    let conveyor_api::copilot::proposal::ExecutionError::Action(action) = &error else {
        panic!("the refusal must come from the gate, not the store: {error:?}");
    };
    assert_eq!(action.status, 403, "{}", action.detail);
    assert_eq!(action.code, "approval_wrong_target");
    // The refusal IS recorded — that is why the gate lives inside the invocation's transaction
    // rather than before it — so the row exists and says `refused`. What must NOT happen is an
    // invocation that ran.
    assert_eq!(copilot::invocations(&pg, tenant.as_uuid(), ACTION).await, 1);
    let outcome: String = sqlx::query_scalar(
        "SELECT outcome FROM action_invocation WHERE tenant_id = $1 AND action = $2",
    )
    .bind(tenant.as_uuid())
    .bind(ACTION)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the invocation outcome");
    assert_eq!(
        outcome, "refused",
        "the gate's refusal is what was recorded"
    );
}

/// v1-u5-copilot-gate-quorum — the tenant's policy quorum reaches both doors.
///
/// The proposal is the gate-opening door a copilot tool call uses; the invoke boundary is the
/// door that authorises the destructive call. The policy row sets THREE decisions for
/// `ops.mitigate` — the only floor (owner ruling 2026-12-04) — so a three-decision gate proves
/// the policy was read, and an approval opened at two must authorise nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_policy_quorum_reaches_the_proposal_and_the_gate() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    copilot::member(&pg, seeded.tenant_id, "ada", "admin").await;
    sqlx::query(
        "INSERT INTO approval_policy
             (tenant_id, action, approval, self_approval, approver_kind, conditions,
              required_decisions, updated_by)
         VALUES ($1, 'ops.mitigate', 'required', 'forbidden', 'human', '{}'::jsonb, 3, $2)",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("the tenant's policy raises the quorum");

    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    let incident = Uuid::now_v7();
    model.tool_call("ops_mitigate", mitigation_input(incident, 3));
    let conversation = copilot::conversation(&running, "dev:ada").await;
    let (status, body) = copilot::turn(&running, "dev:ada", conversation, "mitigate it").await;
    assert_eq!(status, 201, "{body}");
    let approval_id =
        Uuid::parse_str(body["proposal_id"].as_str().expect("a proposal id")).expect("uuid");

    // The proposal opens at the POLICY's three decisions, the only floor.
    assert_eq!(
        recorded_quorum(&pg, seeded.tenant, approval_id).await,
        3,
        "a copilot proposal must open at the tenant policy's quorum"
    );

    // One decision leaves the gate pending and executes nothing.
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            copilot::support::REVIEWER,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");
    let outcome = execute(
        &running.state.pool,
        &running.state.config.app_key,
        seeded.tenant,
        approval_id,
    )
    .await
    .expect("execute the proposal");
    assert!(
        matches!(outcome, Execution::Skipped),
        "one decision must not authorise a three-decision gate: {outcome:?}"
    );

    // An approval opened below the policy is refused at the call even when the gate is approved:
    // the invoke boundary re-reads the floor rather than trusting whoever opened the gate.
    sqlx::query("UPDATE approval SET required_decisions = 2 WHERE id = $1")
        .bind(approval_id)
        .execute(&pg.super_pool)
        .await
        .expect("open the gate below the policy");
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            copilot::support::REVIEWER_TWO,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");
    let error = execute(
        &running.state.pool,
        &running.state.config.app_key,
        seeded.tenant,
        approval_id,
    )
    .await
    .expect_err("an approval below the policy must refuse the execution");
    let conveyor_api::copilot::proposal::ExecutionError::Action(action) = &error else {
        panic!("the refusal must come from the gate, not the store: {error:?}");
    };
    assert_eq!(action.status, 403, "{}", action.detail);
    assert_eq!(action.code, "approval_below_policy");
}

/// T7 (#958) — a cluster verb is not a copilot tool: the model's call is refused by name and no
/// question is opened, because the broker is the only door and it needs a run's binding.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cluster_verb_is_not_a_copilot_tool() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    copilot::member(&pg, seeded.tenant_id, "ada", "admin").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    model.tool_call(
        "ops_scale",
        json!({"namespace": "kube-system", "deployment": "conveyor", "replicas": 3,
               "dry_run": true}),
    );
    let conversation = copilot::conversation(&running, "dev:ada").await;
    let (status, body) = copilot::turn(&running, "dev:ada", conversation, "scale it").await;
    assert_eq!(status, 201, "the turn is recorded as refused: {body}");
    assert_eq!(body["turn"]["meta"]["status"], "refused", "{body}");
    assert!(
        body["turn"]["meta"]["error"]["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("ops_scale")),
        "the refusal names the tool: {body}"
    );

    let mut tx = conveyor_store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the read");
    let gates: i64 = sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
        .bind(seeded.tenant.as_uuid())
        .fetch_one(&mut *tx)
        .await
        .expect("count the gates");
    tx.commit().await.expect("commit");
    assert_eq!(gates, 0, "a refused tool call opens no approval");
}

/// T7 (#958) — an ALREADY approved proposal for a cluster verb cannot execute either: the
/// closure is at the shared `invoke`, so a person's approval does not reopen the direct path.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_approved_cluster_verb_proposal_refuses_at_execution() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    let proposer = copilot::member(&pg, seeded.tenant_id, "ada", "admin").await;

    // The row a pre-#958 proposal left behind: approved, proposer known, the exact input in
    // `meta.input` (no sealed member, because the action carries no secret).
    let approval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, requested_by, meta)
         VALUES ($1, 'ops.scale', 'copilot.action', 'approved', 2, $2, $3)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(proposer)
    .bind(json!({
        "action": "ops.scale",
        "input": {"namespace": "conveyor", "deployment": "conveyor",
                  "replicas": 3, "dry_run": true},
        "target": "conveyor/deployment/conveyor/scale/3",
        "proposer": {"actor_id": proposer, "actor_kind": "user", "role": "admin"},
    }))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the legacy proposal");

    let running = copilot::support::Running::start(&pg).await;
    let error = execute(
        &running.state.pool,
        &running.state.config.app_key,
        seeded.tenant,
        approval_id,
    )
    .await
    .expect_err("the cluster verb is not directly callable");
    let conveyor_api::copilot::proposal::ExecutionError::Action(action) = &error else {
        panic!("the refusal must come from invoke, not the store: {error:?}");
    };
    assert_eq!(action.status, 403, "{}", action.detail);
    assert_eq!(action.code, "internal_action");
    // A precheck refusal writes no invocation: the closure is before any handler transaction.
    let invocations: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM action_invocation WHERE tenant_id = $1 AND action = 'ops.scale'",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the invocations");
    assert_eq!(invocations, 0, "a refused direct call is not an invocation");
}
