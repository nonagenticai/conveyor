//! S4.2 / D91 — the autonomy ceiling resolution and its enforcement at the invocation gate.
//!
//! `cargo test -p conveyor-actions --test autonomy_enforcement`.
//!
//! Resolution (`store::autonomy::effective_ceiling_tx`): the strictest of the
//! `capability_autonomy` ceiling (programme row else tenant default, when a row exists) and the
//! `programme.autonomy_ceiling` / `project.autonomy_ceiling` dials, narrow-only, with `None` when
//! nothing is set anywhere.
//!
//! Enforcement (`conveyor_actions::invoke`'s precheck gate): a run- or conversation-attributed
//! side-effecting call honours the resolved level — `off` refuses (reads stay open), `assist`
//! turns writes into approved proposals (`approval_required` without one), `approval` requires
//! an approval at the tenant policy's quorum floor (dual control), `automatic` proceeds — while
//! no ceiling set anywhere is today's unchanged behaviour, and an existing `capability_autonomy`
//! row is honoured when present.

mod support;

use conveyor_auth::Role;
use conveyor_domain::inference::CallerKind;
use conveyor_store::approval::NewApproval;
use conveyor_store::approval_policy::ApprovalPolicy;
use conveyor_store::autonomy::{AutonomyCeiling, effective_ceiling_tx, set_ceiling_tx};
use conveyor_store::begin_scoped;
use conveyor_store::run::{NewRun, insert_run_tx};
use serde_json::{Value, json};
use uuid::Uuid;

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    programme_id: Uuid,
    project_id: Uuid,
    run_id: Uuid,
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// A tenant with one programme, one project inside it and one run on that project.
async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let programme_id: Uuid =
        sqlx::query_scalar("INSERT INTO programme (tenant_id, name) VALUES ($1, $2) RETURNING id")
            .bind(seeded.tenant_id)
            .bind(format!("Autonomy programme {}", Uuid::now_v7().simple()))
            .fetch_one(&pg.super_pool)
            .await
            .expect("insert the programme");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id) \
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("AUT-{}", Uuid::now_v7().simple()))
    .bind("Autonomy project")
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    let run_id = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the run insert");
        let run = insert_run_tx(&mut tx, seeded.tenant, &NewRun::new(project_id, None))
            .await
            .expect("insert the run");
        tx.commit().await.expect("commit the run");
        run.id
    };
    Fixture {
        pg,
        seeded,
        programme_id,
        project_id,
        run_id,
    }
}

async fn set_programme_ceiling(fixture: &Fixture, ceiling: Option<&str>) {
    sqlx::query("UPDATE programme SET autonomy_ceiling = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.seeded.tenant_id)
        .bind(fixture.programme_id)
        .bind(ceiling)
        .execute(&fixture.pg.super_pool)
        .await
        .expect("set the programme ceiling");
}

async fn set_project_ceiling(fixture: &Fixture, ceiling: Option<&str>) {
    sqlx::query("UPDATE project SET autonomy_ceiling = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.seeded.tenant_id)
        .bind(fixture.project_id)
        .bind(ceiling)
        .execute(&fixture.pg.super_pool)
        .await
        .expect("set the project ceiling");
}

async fn set_capability_ceiling(
    fixture: &Fixture,
    capability_id: Uuid,
    programme_id: Option<Uuid>,
    ceiling: &str,
) {
    let mut tx = begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
        .await
        .expect("scope the capability ceiling write");
    set_ceiling_tx(
        &mut tx,
        fixture.seeded.tenant,
        capability_id,
        programme_id,
        ceiling,
        None,
    )
    .await
    .expect("set the capability ceiling");
    tx.commit().await.expect("commit the capability ceiling");
}

/// A capability whose patterns cover the fixture's write probe (`capabilities.create`), created
/// directly (no usage attribution, so the invocation gate is not in the way).
async fn create_capability(fixture: &Fixture, code: &str) -> Uuid {
    let outcome = conveyor_actions::invoke(
        &fixture.pg.runtime,
        conveyor_actions::registry(),
        fixture.seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: "capabilities.create".to_owned(),
            input: json!({
                "code": code,
                "label": "Autonomy enforcement",
                "action_patterns": ["capabilities.create"],
            }),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: fixture.seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some("rid-create-capability".to_owned()),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .expect("create the capability");
    let id = output(&outcome.body)["id"]
        .as_str()
        .expect("the created capability id");
    Uuid::parse_str(id).expect("the capability id is a uuid")
}

async fn link_run_capability(fixture: &Fixture, capability_id: Uuid) {
    sqlx::query("UPDATE run SET capability_id = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.seeded.tenant_id)
        .bind(fixture.run_id)
        .bind(capability_id)
        .execute(&fixture.pg.super_pool)
        .await
        .expect("link the run's capability");
}

/// Invoke one action attributed to the fixture's run.
async fn call_run(
    fixture: &Fixture,
    action: &str,
    input: Value,
    approval_id: Option<Uuid>,
) -> Result<Value, conveyor_actions::ActionError> {
    conveyor_actions::invoke(
        &fixture.pg.runtime,
        conveyor_actions::registry(),
        fixture.seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id,
            actor_id: fixture.seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-{action}")),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: Some(conveyor_actions::UsageContext {
                caller_kind: CallerKind::AgentRun,
                run_id: Some(fixture.run_id),
                run_step_id: None,
                conversation_turn_id: None,
                eval_run_id: None,
                prompt_ref: None,
                prompt_version: None,
                prompt_sha256: None,
                correlation_id: None,
                benchmark_case_id: None,
            }),
        },
    )
    .await
    .map(|outcome| {
        assert!(
            matches!(outcome.status, 200 | 201),
            "{action}: {}",
            outcome.body
        );
        outcome.body["output"].clone()
    })
}

/// Invoke one action attributed to a copilot conversation turn (the seat-turn lane).
async fn call_turn(
    fixture: &Fixture,
    turn_id: Uuid,
    action: &str,
    input: Value,
    approval_id: Option<Uuid>,
) -> Result<Value, conveyor_actions::ActionError> {
    conveyor_actions::invoke(
        &fixture.pg.runtime,
        conveyor_actions::registry(),
        fixture.seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id,
            actor_id: fixture.seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-{action}")),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: Some(conveyor_actions::UsageContext {
                caller_kind: CallerKind::Copilot,
                run_id: None,
                run_step_id: None,
                conversation_turn_id: Some(turn_id),
                eval_run_id: None,
                prompt_ref: None,
                prompt_version: None,
                prompt_sha256: None,
                correlation_id: None,
                benchmark_case_id: None,
            }),
        },
    )
    .await
    .map(|outcome| {
        assert!(
            matches!(outcome.status, 200 | 201),
            "{action}: {}",
            outcome.body
        );
        outcome.body["output"].clone()
    })
}

fn probe(sequence: usize) -> Value {
    json!({
        "code": format!("autonomy_probe_{sequence}_{}", Uuid::now_v7().simple()),
        "label": "Autonomy probe",
        "action_patterns": ["capabilities.create"],
    })
}

async fn capability_count(fixture: &Fixture) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM capability WHERE tenant_id = $1")
        .bind(fixture.seeded.tenant_id)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("count capabilities")
}

/// An approved approval row naming `gate`, at `required_decisions` (the proposal path's shape).
async fn approved(fixture: &Fixture, gate: &str, required_decisions: u16) -> Uuid {
    let mut tx = begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
        .await
        .expect("scope the approval insert");
    let new = NewApproval {
        run_id: None,
        card_id: None,
        project_id: None,
        eval_id: None,
        gate: gate.to_owned(),
        kind: "copilot.action".to_owned(),
        required_decisions,
        requested_by: None,
        expires_at: None,
        callback_url: None,
        correlation_id: None,
        meta: json!({}),
    };
    let approval =
        conveyor_store::approval::insert_approval_tx(&mut tx, fixture.seeded.tenant, &new)
            .await
            .expect("insert the approval");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(approval.id)
        .execute(&mut *tx)
        .await
        .expect("approve the gate");
    tx.commit().await.expect("commit the approval");
    approval.id
}

// ── resolution: strictest of capability / programme / project ceilings ──────────────────────

#[tokio::test]
async fn resolution_is_unset_until_any_ceiling_is_set() {
    let fixture = fixture().await;
    let mut tx = begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
        .await
        .expect("scope the read");

    let none = effective_ceiling_tx(
        &mut tx,
        fixture.seeded.tenant,
        None,
        Some(fixture.programme_id),
        Some(fixture.project_id),
    )
    .await
    .expect("resolve with no ceilings");
    assert_eq!(none, None, "no row and no scope ceiling is unset");
    let _ = tx.rollback().await;

    // A capability_autonomy row makes the ceiling in force even with no scope ceiling.
    let capability_id = create_capability(&fixture, "autonomy_unset_probe").await;
    set_capability_ceiling(&fixture, capability_id, None, "automatic").await;
    let mut tx = begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
        .await
        .expect("scope the read");
    let from_capability = effective_ceiling_tx(
        &mut tx,
        fixture.seeded.tenant,
        Some(capability_id),
        Some(fixture.programme_id),
        Some(fixture.project_id),
    )
    .await
    .expect("resolve with a capability row");
    assert_eq!(
        from_capability,
        Some(AutonomyCeiling::Automatic),
        "a capability row alone is in force"
    );
}

#[tokio::test]
async fn resolution_takes_the_strictest_and_scope_never_raises() {
    let fixture = fixture().await;
    let capability_id = create_capability(&fixture, "autonomy_min_probe").await;

    // Tenant capability ceiling automatic; the programme narrows to approval.
    set_capability_ceiling(&fixture, capability_id, None, "automatic").await;
    set_programme_ceiling(&fixture, Some("approval")).await;
    let mut tx = begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
        .await
        .expect("scope the read");
    let narrowed = effective_ceiling_tx(
        &mut tx,
        fixture.seeded.tenant,
        Some(capability_id),
        Some(fixture.programme_id),
        Some(fixture.project_id),
    )
    .await
    .expect("resolve the programme narrowing");
    assert_eq!(narrowed, Some(AutonomyCeiling::Approval));

    // The project narrows further to assist (programme ceiling still approval).
    let _ = tx.rollback().await;
    set_project_ceiling(&fixture, Some("assist")).await;
    let mut tx = begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
        .await
        .expect("scope the read");
    let project = effective_ceiling_tx(
        &mut tx,
        fixture.seeded.tenant,
        Some(capability_id),
        Some(fixture.programme_id),
        Some(fixture.project_id),
    )
    .await
    .expect("resolve the project narrowing");
    assert_eq!(project, Some(AutonomyCeiling::Assist));

    // A scope ceiling can never raise above the capability ceiling: capability assist with
    // automatic programme and project stays assist.
    let _ = tx.rollback().await;
    set_capability_ceiling(&fixture, capability_id, None, "assist").await;
    set_programme_ceiling(&fixture, Some("automatic")).await;
    set_project_ceiling(&fixture, Some("automatic")).await;
    let mut tx = begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
        .await
        .expect("scope the read");
    let ceiling = effective_ceiling_tx(
        &mut tx,
        fixture.seeded.tenant,
        Some(capability_id),
        Some(fixture.programme_id),
        Some(fixture.project_id),
    )
    .await
    .expect("resolve the narrow-only floor");
    assert_eq!(
        ceiling,
        Some(AutonomyCeiling::Assist),
        "scope ceilings narrow only; they never raise past capability_autonomy"
    );
}

#[tokio::test]
async fn resolution_honours_the_programme_capability_row_and_a_project_only_scope() {
    let fixture = fixture().await;
    let capability_id = create_capability(&fixture, "autonomy_precedence_probe").await;

    // Tenant default off; the programme's capability row overrides it, as before (authority.autonomy
    // semantics are unchanged by this slice).
    set_capability_ceiling(&fixture, capability_id, None, "off").await;
    set_capability_ceiling(
        &fixture,
        capability_id,
        Some(fixture.programme_id),
        "automatic",
    )
    .await;
    let mut tx = begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
        .await
        .expect("scope the read");
    let programme = effective_ceiling_tx(
        &mut tx,
        fixture.seeded.tenant,
        Some(capability_id),
        Some(fixture.programme_id),
        Some(fixture.project_id),
    )
    .await
    .expect("resolve the programme capability row");
    assert_eq!(programme, Some(AutonomyCeiling::Automatic));
    let tenant = effective_ceiling_tx(
        &mut tx,
        fixture.seeded.tenant,
        Some(capability_id),
        None,
        None,
    )
    .await
    .expect("resolve the tenant default row");
    assert_eq!(tenant, Some(AutonomyCeiling::Off));

    // A project-only resolution picks up the project's programme ceiling and the capability's
    // programme row for that programme.
    let _ = tx.rollback().await;
    set_programme_ceiling(&fixture, Some("approval")).await;
    let mut tx = begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
        .await
        .expect("scope the read");
    let project_only = effective_ceiling_tx(
        &mut tx,
        fixture.seeded.tenant,
        Some(capability_id),
        None,
        Some(fixture.project_id),
    )
    .await
    .expect("resolve by project only");
    assert_eq!(
        project_only,
        Some(AutonomyCeiling::Approval),
        "the project's programme carries the narrowing ceiling"
    );
}

// ── authority.autonomy reads the scope ceilings ─────────────────────────────────────────────

#[tokio::test]
async fn authority_autonomy_narrows_with_programme_and_project_ceiling() {
    let fixture = fixture().await;
    let created = conveyor_actions::invoke(
        &fixture.pg.runtime,
        conveyor_actions::registry(),
        fixture.seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: "capabilities.create".to_owned(),
            input: json!({
                "code": "authority_autonomy_scope",
                "label": "Autonomy scope",
                "action_patterns": ["blog.publish"],
            }),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: fixture.seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some("rid-create-autonomy-capability".to_owned()),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .expect("capabilities.create");
    let capability_id =
        Uuid::parse_str(output(&created.body)["id"].as_str().expect("capability id"))
            .expect("uuid");

    // A delivery grant above `write` lets the stored ceiling stand on its own.
    {
        let mut tx = begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
            .await
            .expect("scope the grant");
        conveyor_store::job_authority::set(
            &mut tx,
            fixture.seeded.tenant,
            "delivery",
            "blog.publish",
            true,
            "dev:alice",
        )
        .await
        .expect("grant delivery");
        tx.commit().await.expect("commit the grant");
    }
    set_capability_ceiling(&fixture, capability_id, None, "automatic").await;
    set_programme_ceiling(&fixture, Some("approval")).await;
    set_project_ceiling(&fixture, Some("assist")).await;

    let read = conveyor_actions::invoke(
        &fixture.pg.runtime,
        conveyor_actions::registry(),
        fixture.seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: "authority.autonomy".to_owned(),
            input: json!({
                "capability_id": capability_id,
                "programme_id": fixture.programme_id,
                "project_id": fixture.project_id,
            }),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: fixture.seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some("rid-autonomy-scope".to_owned()),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .expect("authority.autonomy");
    let body = output(&read.body);
    assert_eq!(body["ceiling"].as_str(), Some("assist"), "{body}");
    assert_eq!(body["mode"].as_str(), Some("assist"), "{body}");
    let expected_project = fixture.project_id.to_string();
    assert_eq!(
        body["project_id"].as_str(),
        Some(expected_project.as_str()),
        "{body}"
    );

    // A programme ceiling of off wins over the higher capability ceiling.
    set_programme_ceiling(&fixture, Some("off")).await;
    let read = conveyor_actions::invoke(
        &fixture.pg.runtime,
        conveyor_actions::registry(),
        fixture.seeded.tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: "authority.autonomy".to_owned(),
            input: json!({
                "capability_id": capability_id,
                "programme_id": fixture.programme_id,
                "project_id": fixture.project_id,
            }),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: fixture.seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some("rid-autonomy-scope-off".to_owned()),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .expect("authority.autonomy");
    let body = output(&read.body);
    assert_eq!(body["ceiling"].as_str(), Some("off"), "{body}");
    assert_eq!(body["mode"].as_str(), Some("off"), "{body}");
    assert_eq!(body["decided_by"].as_str(), Some("ceiling"), "{body}");
}

// ── enforcement at the invocation gate ─────────────────────────────────────────────────────

#[tokio::test]
async fn unset_ceiling_keeps_todays_behaviour() {
    let fixture = fixture().await;
    let before = capability_count(&fixture).await;
    call_run(&fixture, "capabilities.create", probe(1), None)
        .await
        .expect("an unset ceiling adds no refusal and no proposal requirement");
    assert_eq!(capability_count(&fixture).await, before + 1);
}

#[tokio::test]
async fn off_refuses_write_and_leaves_reads_open() {
    let fixture = fixture().await;
    set_project_ceiling(&fixture, Some("off")).await;
    let before = capability_count(&fixture).await;

    let refused = call_run(&fixture, "capabilities.create", probe(2), None)
        .await
        .expect_err("off refuses a write effect");
    assert_eq!(refused.status, 403, "{refused:?}");
    assert_eq!(refused.code, "autonomy_ceiling", "{refused:?}");
    assert_eq!(
        capability_count(&fixture).await,
        before,
        "a refused write produces no direct effect"
    );

    // An approved approval does not bypass `off` — the ceiling forbids the write effect outright.
    let approval = approved(&fixture, "capabilities.create", 1).await;
    let refused = call_run(&fixture, "capabilities.create", probe(3), Some(approval))
        .await
        .expect_err("off refuses a write effect even with an approval");
    assert_eq!(refused.code, "autonomy_ceiling", "{refused:?}");

    // Reads stay open.
    call_run(&fixture, "capabilities.list", json!({}), None)
        .await
        .expect("a read is allowed under off");
}

#[tokio::test]
async fn assist_turns_a_write_into_an_approved_proposal() {
    let fixture = fixture().await;
    set_project_ceiling(&fixture, Some("assist")).await;
    let before = capability_count(&fixture).await;

    let refused = call_run(&fixture, "capabilities.create", probe(4), None)
        .await
        .expect_err("assist requires an approved proposal/approval");
    assert_eq!(refused.status, 403, "{refused:?}");
    assert_eq!(refused.code, "approval_required", "{refused:?}");
    assert_eq!(
        capability_count(&fixture).await,
        before,
        "no direct effect before approval"
    );

    // The decided proposal carries an approved approval naming the action (kind copilot.action,
    // gate = the action); execution proceeds within the existing grants.
    let approval = approved(&fixture, "capabilities.create", 1).await;
    call_run(&fixture, "capabilities.create", probe(5), Some(approval))
        .await
        .expect("an approved proposal executes under assist");
    assert_eq!(capability_count(&fixture).await, before + 1);
}

#[tokio::test]
async fn approval_requires_an_approval_at_the_tenant_quorum() {
    let fixture = fixture().await;
    set_project_ceiling(&fixture, Some("approval")).await;

    let refused = call_run(&fixture, "capabilities.create", probe(6), None)
        .await
        .expect_err("approval requires an approved approval");
    assert_eq!(refused.code, "approval_required", "{refused:?}");

    // A single-decision approval passes the default (one-decision) policy floor.
    let single = approved(&fixture, "capabilities.create", 1).await;
    call_run(&fixture, "capabilities.create", probe(7), Some(single))
        .await
        .expect("a one-decision approval satisfies the default policy floor");

    // Under a two-decision (dual-control) tenant policy, a one-decision approval is below the
    // floor and is refused, exactly as `require_approval_tx` refuses `approval_below_policy`.
    {
        let mut tx = begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
            .await
            .expect("scope the policy write");
        let mut policy = ApprovalPolicy::default_for("capabilities.create");
        policy.required_decisions = 2;
        conveyor_store::approval_policy::set(
            &mut tx,
            fixture.seeded.tenant,
            &policy,
            Some(fixture.seeded.user_id),
        )
        .await
        .expect("set the dual-control policy");
        tx.commit().await.expect("commit the policy");
    }
    let refused = call_run(&fixture, "capabilities.create", probe(8), Some(single))
        .await
        .expect_err("a one-decision approval is below the two-decision floor");
    assert_eq!(refused.code, "approval_below_policy", "{refused:?}");

    let dual = approved(&fixture, "capabilities.create", 2).await;
    call_run(&fixture, "capabilities.create", probe(9), Some(dual))
        .await
        .expect("a two-decision approval meets the dual-control floor");
}

#[tokio::test]
async fn automatic_proceeds_within_existing_grants() {
    let fixture = fixture().await;
    set_programme_ceiling(&fixture, Some("automatic")).await;
    set_project_ceiling(&fixture, Some("automatic")).await;
    let before = capability_count(&fixture).await;
    call_run(&fixture, "capabilities.create", probe(10), None)
        .await
        .expect("automatic proceeds without an approval");
    assert_eq!(capability_count(&fixture).await, before + 1);
}

#[tokio::test]
async fn existing_capability_autonomy_row_is_honoured_and_narrowed_by_scope() {
    let fixture = fixture().await;
    let capability_id = create_capability(&fixture, "autonomy_gate_probe").await;
    link_run_capability(&fixture, capability_id).await;
    set_capability_ceiling(&fixture, capability_id, None, "off").await;

    // The capability row alone is in force on the run's scope.
    let refused = call_run(&fixture, "capabilities.create", probe(11), None)
        .await
        .expect_err("the capability_autonomy row gates the run's write");
    assert_eq!(refused.code, "autonomy_ceiling", "{refused:?}");

    // Capability automatic raised by a scope automatic: the capability row stands (automatic).
    set_capability_ceiling(&fixture, capability_id, None, "automatic").await;
    set_programme_ceiling(&fixture, Some("automatic")).await;
    call_run(&fixture, "capabilities.create", probe(12), None)
        .await
        .expect("automatic proceeds within existing grants");

    // Capability automatic narrowed by the project ceiling assist: writes need an approval.
    set_project_ceiling(&fixture, Some("assist")).await;
    let refused = call_run(&fixture, "capabilities.create", probe(13), None)
        .await
        .expect_err("the project ceiling narrows the capability ceiling");
    assert_eq!(refused.code, "approval_required", "{refused:?}");

    // Capability assist cannot be raised by an automatic project: still requires approval.
    set_capability_ceiling(&fixture, capability_id, None, "assist").await;
    set_project_ceiling(&fixture, Some("automatic")).await;
    let refused = call_run(&fixture, "capabilities.create", probe(14), None)
        .await
        .expect_err("a scope ceiling never raises the capability ceiling");
    assert_eq!(refused.code, "approval_required", "{refused:?}");
}

#[tokio::test]
async fn conversation_subject_project_carries_the_ceiling_to_a_turn() {
    let fixture = fixture().await;
    set_project_ceiling(&fixture, Some("off")).await;
    let conversation_id: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation (tenant_id, user_id, title, subject_kind, subject_id) \
         VALUES ($1, $2, 'Scope', 'project', $3) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(fixture.seeded.user_id)
    .bind(fixture.project_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("insert the conversation");
    let turn_id: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation_turn (tenant_id, conversation_id, seq, role, body) \
         VALUES ($1, $2, 1, 'assistant', '') RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(conversation_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("insert the turn");

    let refused = call_turn(&fixture, turn_id, "capabilities.create", probe(15), None)
        .await
        .expect_err("a conversation turn on a project inherits the project ceiling");
    assert_eq!(refused.code, "autonomy_ceiling", "{refused:?}");

    call_turn(&fixture, turn_id, "capabilities.list", json!({}), None)
        .await
        .expect("reads stay open on the conversation lane too");
}
