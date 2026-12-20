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

#[path = "support/mod.rs"]
mod support;

use std::collections::BTreeMap;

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
                call_role: None,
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
                call_role: None,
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

/// An approved gate for a destructive call whose `meta.target` is `target` — the shape
/// `authority.autonomy_set` declares (its `approval_target` is `target_autonomy_set`).
async fn approved_gate(fixture: &Fixture, action: &str, target: &str) -> Uuid {
    let mut tx = begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
        .await
        .expect("scope the gate insert");
    let new = NewApproval {
        run_id: None,
        card_id: None,
        project_id: None,
        eval_id: None,
        gate: action.to_owned(),
        kind: "gate".to_owned(),
        required_decisions: 1,
        requested_by: None,
        expires_at: None,
        callback_url: None,
        correlation_id: None,
        meta: json!({"target": target}),
    };
    let approval =
        conveyor_store::approval::insert_approval_tx(&mut tx, fixture.seeded.tenant, &new)
            .await
            .expect("insert the gate");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(approval.id)
        .execute(&mut *tx)
        .await
        .expect("approve the gate");
    tx.commit().await.expect("commit the gate");
    approval.id
}

/// Invoke one action directly (no run or conversation attribution, so the autonomy ceiling gate
/// does not apply) as a caller with the given role and scope policy.
async fn call_direct(
    fixture: &Fixture,
    role: Role,
    policy: conveyor_auth::ScopePolicy,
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
            role,
            policy,
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-{action}")),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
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

/// Invoke one action directly as the fixture's admin user, with no usage attribution.
async fn call_admin(
    fixture: &Fixture,
    action: &str,
    input: Value,
    approval_id: Option<Uuid>,
) -> Result<Value, conveyor_actions::ActionError> {
    call_direct(
        fixture,
        Role::Admin,
        conveyor_auth::ScopePolicy::new(BTreeMap::new()),
        action,
        input,
        approval_id,
    )
    .await
}

/// Set a programme or project scope ceiling through `authority.autonomy_set`, naming an approved
/// destructive gate for that scope's canonical target.
async fn set_scope_ceiling_via_action(
    fixture: &Fixture,
    scope_kind: &str,
    scope_id: Uuid,
    ceiling: &str,
) -> Result<Value, conveyor_actions::ActionError> {
    let target = format!("{scope_kind}/{scope_id}/autonomy");
    let approval = approved_gate(fixture, "authority.autonomy_set", &target).await;
    call_admin(
        fixture,
        "authority.autonomy_set",
        json!({"scope_kind": scope_kind, "scope_id": scope_id, "ceiling": ceiling}),
        Some(approval),
    )
    .await
}

async fn programme_ceiling(fixture: &Fixture) -> Option<String> {
    let value: Option<String> = sqlx::query_scalar(
        "SELECT autonomy_ceiling FROM programme WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(fixture.programme_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("read the programme ceiling");
    value
}

async fn project_ceiling(fixture: &Fixture) -> Option<String> {
    let value: Option<String> =
        sqlx::query_scalar("SELECT autonomy_ceiling FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(fixture.seeded.tenant_id)
            .bind(fixture.project_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("read the project ceiling");
    value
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

// ── authority.autonomy_set: the programme/project scope ceilings (S4.2 open item (a)) ───────

#[tokio::test]
async fn autonomy_set_programme_ceiling_is_enforced_by_the_invoke_gate() {
    let fixture = fixture().await;
    assert_eq!(
        programme_ceiling(&fixture).await,
        None,
        "the scope dial starts unset"
    );

    let out = set_scope_ceiling_via_action(&fixture, "programme", fixture.programme_id, "off")
        .await
        .expect("set the programme ceiling");
    let programme_str = fixture.programme_id.to_string();
    assert_eq!(out["scope_kind"].as_str(), Some("programme"), "{out}");
    assert_eq!(
        out["scope_id"].as_str(),
        Some(programme_str.as_str()),
        "{out}"
    );
    assert_eq!(out["ceiling"].as_str(), Some("off"), "{out}");
    assert_eq!(out["version"].as_i64(), Some(2), "{out}");
    assert!(
        out.get("capability_id").is_none(),
        "a scope write omits capability_id: {out}"
    );
    assert_eq!(programme_ceiling(&fixture).await.as_deref(), Some("off"));

    // The run's project is in the programme: the programme ceiling `off` gates the write.
    let before = capability_count(&fixture).await;
    let refused = call_run(&fixture, "capabilities.create", probe(30), None)
        .await
        .expect_err("the programme ceiling off refuses writes on the project's runs");
    assert_eq!(refused.status, 403, "{refused:?}");
    assert_eq!(refused.code, "autonomy_ceiling", "{refused:?}");
    assert_eq!(
        capability_count(&fixture).await,
        before,
        "a refused write produces no direct effect"
    );
    call_run(&fixture, "capabilities.list", json!({}), None)
        .await
        .expect("reads stay open under the programme ceiling");

    // Raising the dial to automatic lets the write through again.
    let raised =
        set_scope_ceiling_via_action(&fixture, "programme", fixture.programme_id, "automatic")
            .await
            .expect("raise the programme ceiling");
    assert_eq!(raised["ceiling"].as_str(), Some("automatic"), "{raised}");
    assert_eq!(raised["version"].as_i64(), Some(3), "{raised}");
    call_run(&fixture, "capabilities.create", probe(31), None)
        .await
        .expect("automatic proceeds within existing grants");
    assert_eq!(capability_count(&fixture).await, before + 1);
}

#[tokio::test]
async fn autonomy_set_project_ceiling_is_enforced_by_the_invoke_gate() {
    let fixture = fixture().await;
    let out = set_scope_ceiling_via_action(&fixture, "project", fixture.project_id, "assist")
        .await
        .expect("set the project ceiling");
    let project_str = fixture.project_id.to_string();
    assert_eq!(out["scope_kind"].as_str(), Some("project"), "{out}");
    assert_eq!(
        out["scope_id"].as_str(),
        Some(project_str.as_str()),
        "{out}"
    );
    assert_eq!(out["ceiling"].as_str(), Some("assist"), "{out}");
    assert_eq!(out["version"].as_i64(), Some(2), "{out}");
    assert!(out.get("capability_id").is_none(), "{out}");
    assert!(out.get("programme_id").is_none(), "{out}");
    assert_eq!(project_ceiling(&fixture).await.as_deref(), Some("assist"));

    // assist: a write without an approval is refused; an approved one executes.
    let before = capability_count(&fixture).await;
    let refused = call_run(&fixture, "capabilities.create", probe(32), None)
        .await
        .expect_err("assist requires an approved approval");
    assert_eq!(refused.code, "approval_required", "{refused:?}");
    assert_eq!(capability_count(&fixture).await, before);
    let approval = approved(&fixture, "capabilities.create", 1).await;
    call_run(&fixture, "capabilities.create", probe(33), Some(approval))
        .await
        .expect("assist executes with an approved approval");
    assert_eq!(capability_count(&fixture).await, before + 1);

    // approval: the write again needs an approved approval.
    set_scope_ceiling_via_action(&fixture, "project", fixture.project_id, "approval")
        .await
        .expect("set the project ceiling to approval");
    let refused = call_run(&fixture, "capabilities.create", probe(34), None)
        .await
        .expect_err("approval requires an approved approval");
    assert_eq!(refused.code, "approval_required", "{refused:?}");

    // automatic: proceeds without an approval.
    set_scope_ceiling_via_action(&fixture, "project", fixture.project_id, "automatic")
        .await
        .expect("set the project ceiling to automatic");
    call_run(&fixture, "capabilities.create", probe(35), None)
        .await
        .expect("automatic proceeds without an approval");

    // off: refuses the write outright.
    set_scope_ceiling_via_action(&fixture, "project", fixture.project_id, "off")
        .await
        .expect("set the project ceiling to off");
    let rejected = call_run(&fixture, "capabilities.create", probe(36), None)
        .await
        .expect_err("off refuses writes");
    assert_eq!(rejected.status, 403, "{rejected:?}");
    assert_eq!(rejected.code, "autonomy_ceiling", "{rejected:?}");
}

#[tokio::test]
async fn autonomy_set_writes_each_level_and_refuses_an_unknown_ceiling() {
    let fixture = fixture().await;

    let mut programme_version = 1i64;
    for level in ["off", "assist", "approval", "automatic"] {
        programme_version += 1;
        let out = set_scope_ceiling_via_action(&fixture, "programme", fixture.programme_id, level)
            .await
            .expect("set the programme ceiling");
        assert_eq!(out["ceiling"].as_str(), Some(level), "{out}");
        assert_eq!(out["version"].as_i64(), Some(programme_version), "{out}");
        assert_eq!(programme_ceiling(&fixture).await.as_deref(), Some(level));
    }

    let mut project_version = 1i64;
    for level in ["off", "assist", "approval", "automatic"] {
        project_version += 1;
        let out = set_scope_ceiling_via_action(&fixture, "project", fixture.project_id, level)
            .await
            .expect("set the project ceiling");
        assert_eq!(out["ceiling"].as_str(), Some(level), "{out}");
        assert_eq!(out["version"].as_i64(), Some(project_version), "{out}");
        assert_eq!(project_ceiling(&fixture).await.as_deref(), Some(level));
    }

    // An unknown vocabulary is 422 on both scope paths and writes nothing.
    for kind in ["programme", "project"] {
        let id = if kind == "programme" {
            fixture.programme_id
        } else {
            fixture.project_id
        };
        let target = format!("{kind}/{id}/autonomy");
        let approval = approved_gate(&fixture, "authority.autonomy_set", &target).await;
        let error = call_admin(
            &fixture,
            "authority.autonomy_set",
            json!({"scope_kind": kind, "scope_id": id, "ceiling": "sometimes"}),
            Some(approval),
        )
        .await
        .expect_err("an unknown ceiling is refused");
        assert_eq!(error.status, 422, "{error:?}");
        assert_eq!(error.code, "action-invalid-input", "{error:?}");
    }
    assert_eq!(
        programme_ceiling(&fixture).await.as_deref(),
        Some("automatic"),
        "the refused writes left the last valid level"
    );
    assert_eq!(
        project_ceiling(&fixture).await.as_deref(),
        Some("automatic"),
        "the refused writes left the last valid level"
    );
}

#[tokio::test]
async fn autonomy_set_requires_exactly_one_path_and_keeps_the_capability_path() {
    let fixture = fixture().await;

    // Neither path: 422.
    let error = call_admin(
        &fixture,
        "authority.autonomy_set",
        json!({"ceiling": "off"}),
        None,
    )
    .await
    .expect_err("no path is refused");
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.code, "action-invalid-input", "{error:?}");

    // Both paths: 422.
    let capability_id = create_capability(&fixture, "autonomy_set_both_paths").await;
    let error = call_admin(
        &fixture,
        "authority.autonomy_set",
        json!({
            "capability_id": capability_id,
            "scope_kind": "project",
            "scope_id": fixture.project_id,
            "ceiling": "off",
        }),
        None,
    )
    .await
    .expect_err("both paths are refused");
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.code, "action-invalid-input", "{error:?}");

    // Half a scope path, or an unknown scope kind: 422, nothing written.
    for input in [
        json!({"scope_kind": "project", "ceiling": "off"}),
        json!({"scope_id": fixture.project_id, "ceiling": "off"}),
        json!({"scope_kind": "department", "scope_id": fixture.project_id, "ceiling": "off"}),
    ] {
        let error = call_admin(&fixture, "authority.autonomy_set", input, None)
            .await
            .expect_err("a malformed scope path is refused");
        assert_eq!(error.status, 422, "{error:?}");
        assert_eq!(error.code, "action-invalid-input", "{error:?}");
    }
    assert_eq!(programme_ceiling(&fixture).await, None);
    assert_eq!(project_ceiling(&fixture).await, None);

    // The existing capability path is unchanged: capability_id echoed, no scope fields.
    let target = format!("capability/{capability_id}/autonomy");
    let approval = approved_gate(&fixture, "authority.autonomy_set", &target).await;
    let out = call_admin(
        &fixture,
        "authority.autonomy_set",
        json!({"capability_id": capability_id, "ceiling": "assist"}),
        Some(approval),
    )
    .await
    .expect("set the capability ceiling through the original path");
    let capability_str = capability_id.to_string();
    assert_eq!(
        out["capability_id"].as_str(),
        Some(capability_str.as_str()),
        "{out}"
    );
    assert_eq!(out["ceiling"].as_str(), Some("assist"), "{out}");
    assert_eq!(out["version"].as_i64(), Some(1), "{out}");
    assert!(out.get("scope_kind").is_none(), "{out}");
    assert!(out.get("scope_id").is_none(), "{out}");
    assert_eq!(
        programme_ceiling(&fixture).await,
        None,
        "the scope ceilings stay unset"
    );
    assert_eq!(project_ceiling(&fixture).await, None);
}

#[tokio::test]
async fn autonomy_set_is_admin_only() {
    let fixture = fixture().await;
    let target = format!("project/{}/autonomy", fixture.project_id);
    let approval = approved_gate(&fixture, "authority.autonomy_set", &target).await;
    // Grant the declared scope to the member so the refusal is the handler's admin check, not
    // the invoke boundary's scope check.
    let mut grants = BTreeMap::new();
    grants.insert("organisation:write".to_owned(), true);
    let error = call_direct(
        &fixture,
        Role::Member,
        conveyor_auth::ScopePolicy::new(grants),
        "authority.autonomy_set",
        json!({"scope_kind": "project", "scope_id": fixture.project_id, "ceiling": "off"}),
        Some(approval),
    )
    .await
    .expect_err("a member is refused even when the scope is granted");
    assert_eq!(error.status, 403, "{error:?}");
    assert_eq!(error.code, "admin_required", "{error:?}");
    assert_eq!(
        project_ceiling(&fixture).await,
        None,
        "a refused caller writes nothing"
    );
}

#[tokio::test]
async fn autonomy_set_scope_requires_an_existing_row_and_honours_version() {
    let fixture = fixture().await;

    for kind in ["programme", "project"] {
        let id = Uuid::now_v7();
        let target = format!("{kind}/{id}/autonomy");
        let approval = approved_gate(&fixture, "authority.autonomy_set", &target).await;
        let error = call_admin(
            &fixture,
            "authority.autonomy_set",
            json!({"scope_kind": kind, "scope_id": id, "ceiling": "off"}),
            Some(approval),
        )
        .await
        .expect_err("a scope that does not exist is refused");
        assert_eq!(error.status, 404, "{error:?}");
        assert_eq!(error.code, "not_found", "{error:?}");
    }

    // A stale version writes nothing and answers 412.
    let target = format!("programme/{}/autonomy", fixture.programme_id);
    let stale_approval = approved_gate(&fixture, "authority.autonomy_set", &target).await;
    let error = call_admin(
        &fixture,
        "authority.autonomy_set",
        json!({
            "scope_kind": "programme",
            "scope_id": fixture.programme_id,
            "ceiling": "off",
            "version": 99,
        }),
        Some(stale_approval),
    )
    .await
    .expect_err("a stale version is refused");
    assert_eq!(error.status, 412, "{error:?}");
    assert_eq!(error.code, "precondition_failed", "{error:?}");
    assert_eq!(
        programme_ceiling(&fixture).await,
        None,
        "a stale write writes nothing"
    );

    // The version the caller read (1) writes and bumps the row to 2.
    let current_approval = approved_gate(&fixture, "authority.autonomy_set", &target).await;
    let out = call_admin(
        &fixture,
        "authority.autonomy_set",
        json!({
            "scope_kind": "programme",
            "scope_id": fixture.programme_id,
            "ceiling": "off",
            "version": 1,
        }),
        Some(current_approval),
    )
    .await
    .expect("the current version writes");
    assert_eq!(out["version"].as_i64(), Some(2), "{out}");
    assert_eq!(programme_ceiling(&fixture).await.as_deref(), Some("off"));
}

// ── S4.2 hardening: halt exemption, per-level turn lane, fail-closed scope reads ─────────────

/// Insert a conversation (optionally anchored to a subject and/or seat) and one assistant turn.
async fn insert_conversation_turn(
    fixture: &Fixture,
    subject_kind: Option<&str>,
    subject_id: Option<Uuid>,
    position_id: Option<Uuid>,
) -> (Uuid, Uuid) {
    let conversation_id: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation (tenant_id, user_id, title, subject_kind, subject_id, position_id)
         VALUES ($1, $2, 'Autonomy scope', $3, $4, $5) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(fixture.seeded.user_id)
    .bind(subject_kind)
    .bind(subject_id)
    .bind(position_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("insert the conversation");
    let turn_id: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation_turn (tenant_id, conversation_id, seq, role, body)
         VALUES ($1, $2, 1, 'assistant', '') RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(conversation_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("insert the turn");
    (conversation_id, turn_id)
}

/// A position that names no binding and no job: the seat resolver answers `seat_not_bound`.
async fn insert_unresolvable_position(fixture: &Fixture) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO position (tenant_id, chain, scope_kind, title)
         VALUES ($1, 'change', 'tenant', 'Unbound seat') RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("insert the unbound position")
}

/// An earned waiver (D34 shape) for `action` so the destructive gate lets the call through.
async fn waive_destructive_gate(fixture: &Fixture, action: &str) {
    sqlx::query(
        "INSERT INTO approval_policy
             (tenant_id, action, approval, self_approval, approver_kind, conditions,
              expires_at, required_decisions, updated_by)
         VALUES ($1, $2, 'waived', 'forbidden', 'auto', $3, now() + interval '1 day', 1, $4)
         ON CONFLICT (tenant_id, action) DO UPDATE
             SET approval = 'waived',
                 approver_kind = 'auto',
                 conditions = EXCLUDED.conditions,
                 expires_at = EXCLUDED.expires_at,
                 required_decisions = 1,
                 updated_by = EXCLUDED.updated_by",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(action)
    .bind(json!({"max_reverts": 0}))
    .bind(fixture.seeded.user_id)
    .execute(&fixture.pg.super_pool)
    .await
    .expect("waive the destructive gate");
}

/// A seat that resolves all the way to the `capability_agent` read: active internal_agent
/// binding with a parseable release anatomy pinned on an open position.
async fn insert_seated_position(fixture: &Fixture) -> Uuid {
    let tenant = fixture.seeded.tenant_id;
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'seatfail', 'Seat fail')
         RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("industry");
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title, status)
         VALUES ($1, 'seat_fail_job', $2, 'Seat job', 'active') RETURNING id",
    )
    .bind(tenant)
    .bind(industry)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("job");
    let hash = "a".repeat(64);
    let snapshot = json!({"anatomy": {"executor_kind": "internal_agent"}});
    let release: Uuid = sqlx::query_scalar(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(tenant)
    .bind(job)
    .bind(&hash)
    .bind(&snapshot)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("release");
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label) VALUES ($1, 'seat_fail', 'Seat fail')
         RETURNING id",
    )
    .bind(tenant)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("capability");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref)
         VALUES ($1, $2, 'seat_fail_agent', 'tool_agent', 'active', 'agent-model')
         RETURNING id",
    )
    .bind(tenant)
    .bind(capability)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("capability agent");
    let binding: Uuid = sqlx::query_scalar(
        "INSERT INTO job_binding
             (tenant_id, job_id, release_id, release_hash, release_snapshot,
              capability_agent_id, executor_kind, status)
         VALUES ($1, $2, $3, $4, $5, $6, 'internal_agent', 'active') RETURNING id",
    )
    .bind(tenant)
    .bind(job)
    .bind(release)
    .bind(&hash)
    .bind(&snapshot)
    .bind(agent)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("binding");
    sqlx::query_scalar(
        "INSERT INTO position (tenant_id, chain, scope_kind, binding_id, title, status)
         VALUES ($1, 'change', 'tenant', $2, 'Seated position', 'open') RETURNING id",
    )
    .bind(tenant)
    .bind(binding)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("position")
}

#[tokio::test]
async fn halt_set_is_exempt_from_the_invoke_gate_ceiling_at_every_level() {
    for level in ["off", "assist", "approval", "automatic"] {
        let fixture = fixture().await;
        set_project_ceiling(&fixture, Some(level)).await;
        waive_destructive_gate(&fixture, "authority.halt_set").await;
        let output = call_run(
            &fixture,
            "authority.halt_set",
            json!({"halted": true, "reason": format!("ceiling {level} drill")}),
            None,
        )
        .await
        .expect("halt_set is exempt from the autonomy ceiling and waives the destructive gate");
        assert_eq!(output["halted"], true, "{level}: {output}");
        let halted: i64 =
            sqlx::query_scalar("SELECT count(*) FROM tenant_halt WHERE tenant_id = $1")
                .bind(fixture.seeded.tenant_id)
                .fetch_one(&fixture.pg.super_pool)
                .await
                .expect("count the halt row");
        assert_eq!(halted, 1, "{level}: the tenant is halted");
    }
}

#[tokio::test]
async fn conversation_turn_lane_honours_each_level() {
    let fixture = fixture().await;
    let (_conversation, turn_id) =
        insert_conversation_turn(&fixture, Some("project"), Some(fixture.project_id), None).await;

    set_project_ceiling(&fixture, Some("off")).await;
    let refused = call_turn(&fixture, turn_id, "capabilities.create", probe(40), None)
        .await
        .expect_err("off refuses the turn lane's write");
    assert_eq!(refused.status, 403, "{refused:?}");
    assert_eq!(refused.code, "autonomy_ceiling", "{refused:?}");
    call_turn(&fixture, turn_id, "capabilities.list", json!({}), None)
        .await
        .expect("reads stay open under off");

    set_project_ceiling(&fixture, Some("assist")).await;
    let refused = call_turn(&fixture, turn_id, "capabilities.create", probe(41), None)
        .await
        .expect_err("assist requires an approved approval on the turn lane");
    assert_eq!(refused.code, "approval_required", "{refused:?}");
    let approval = approved(&fixture, "capabilities.create", 1).await;
    call_turn(
        &fixture,
        turn_id,
        "capabilities.create",
        probe(42),
        Some(approval),
    )
    .await
    .expect("assist executes with an approved approval");

    set_project_ceiling(&fixture, Some("approval")).await;
    let refused = call_turn(&fixture, turn_id, "capabilities.create", probe(43), None)
        .await
        .expect_err("approval requires an approved approval on the turn lane");
    assert_eq!(refused.code, "approval_required", "{refused:?}");
    let approval = approved(&fixture, "capabilities.create", 1).await;
    call_turn(
        &fixture,
        turn_id,
        "capabilities.create",
        probe(44),
        Some(approval),
    )
    .await
    .expect("approval executes at the default policy floor");

    set_project_ceiling(&fixture, Some("automatic")).await;
    call_turn(&fixture, turn_id, "capabilities.create", probe(45), None)
        .await
        .expect("automatic proceeds without an approval");
}

#[tokio::test]
async fn assist_accepts_an_approval_below_the_policy_floor_while_approval_refuses_it() {
    let fixture = fixture().await;
    // A dual-control tenant policy for the probe action.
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

    // Assist (per contract): any approved approval naming the action authorises the write; the
    // tenant policy quorum floor is `Approval`'s rule, not Assist's.
    set_project_ceiling(&fixture, Some("assist")).await;
    let before = capability_count(&fixture).await;
    let single = approved(&fixture, "capabilities.create", 1).await;
    call_run(&fixture, "capabilities.create", probe(50), Some(single))
        .await
        .expect("assist does not enforce the policy quorum floor");
    assert_eq!(capability_count(&fixture).await, before + 1);

    // Approval: the same single-decision approval is below the two-decision floor and refused.
    set_project_ceiling(&fixture, Some("approval")).await;
    let single = approved(&fixture, "capabilities.create", 1).await;
    let refused = call_run(&fixture, "capabilities.create", probe(51), Some(single))
        .await
        .expect_err("approval enforces the tenant policy quorum floor");
    assert_eq!(refused.status, 403, "{refused:?}");
    assert_eq!(refused.code, "approval_below_policy", "{refused:?}");
    assert_eq!(capability_count(&fixture).await, before + 1);
}

#[tokio::test]
async fn an_unresolvable_conversation_seat_is_refused_not_read_as_no_ceiling() {
    let fixture = fixture().await;
    let position_id = insert_unresolvable_position(&fixture).await;
    let before = capability_count(&fixture).await;

    // A seat-less subject scope (no subject) fails closed instead of resolving an empty scope.
    let (conversation_id, turn_id) =
        insert_conversation_turn(&fixture, None, None, Some(position_id)).await;
    let denied = call_turn(&fixture, turn_id, "capabilities.create", probe(60), None)
        .await
        .expect_err("an unresolvable seat refuses the attributed write");
    assert_eq!(denied.status, 403, "{denied:?}");
    assert_eq!(denied.code, "seat_unresolved", "{denied:?}");
    assert_eq!(capability_count(&fixture).await, before);

    let error = conveyor_actions::invoke::effective_ceiling_for_conversation(
        &fixture.pg.runtime,
        fixture.seeded.tenant,
        conversation_id,
    )
    .await
    .expect_err("the ceiling read fails closed on an unresolvable seat");
    assert_eq!(error.status, 403, "{error:?}");
    assert_eq!(error.code, "seat_unresolved", "{error:?}");

    // Even an `automatic` project subject does not let a broken seat read as "no ceiling": the
    // seat failure is propagated before any ceiling is consulted.
    set_project_ceiling(&fixture, Some("automatic")).await;
    let (_project_conversation, project_turn) = insert_conversation_turn(
        &fixture,
        Some("project"),
        Some(fixture.project_id),
        Some(position_id),
    )
    .await;
    let denied = call_turn(
        &fixture,
        project_turn,
        "capabilities.create",
        probe(61),
        None,
    )
    .await
    .expect_err("a project subject does not mask an unresolvable seat");
    assert_eq!(denied.status, 403, "{denied:?}");
    assert_eq!(denied.code, "seat_unresolved", "{denied:?}");
    assert_eq!(capability_count(&fixture).await, before);
}

#[tokio::test]
async fn scope_read_database_failures_fail_closed() {
    // (a) Seat resolution database failure: renaming `capability_agent` leaves the position and
    // binding readable but turns the agent lookup into a database error.
    {
        let fixture = fixture().await;
        let position_id = insert_seated_position(&fixture).await;
        let (_conversation, turn_id) =
            insert_conversation_turn(&fixture, None, None, Some(position_id)).await;
        let before = capability_count(&fixture).await;
        sqlx::query("ALTER TABLE capability_agent RENAME TO capability_agent_scope_hidden")
            .execute(&fixture.pg.super_pool)
            .await
            .expect("hide capability_agent");
        let error = call_turn(&fixture, turn_id, "capabilities.create", probe(70), None)
            .await
            .expect_err("a seat database error fails closed");
        assert_eq!(error.status, 500, "{error:?}");
        assert_eq!(error.code, "internal_error", "{error:?}");
        assert_eq!(capability_count(&fixture).await, before);
        sqlx::query("ALTER TABLE capability_agent_scope_hidden RENAME TO capability_agent")
            .execute(&fixture.pg.super_pool)
            .await
            .expect("restore capability_agent");
    }

    // (b) Card-subject scope read database failure.
    {
        let fixture = fixture().await;
        let (_conversation, turn_id) =
            insert_conversation_turn(&fixture, Some("card"), Some(Uuid::now_v7()), None).await;
        let before = capability_count(&fixture).await;
        sqlx::query("ALTER TABLE card RENAME TO card_scope_hidden")
            .execute(&fixture.pg.super_pool)
            .await
            .expect("hide card");
        let error = call_turn(&fixture, turn_id, "capabilities.create", probe(71), None)
            .await
            .expect_err("a card scope read failure fails closed");
        assert_eq!(error.status, 500, "{error:?}");
        assert_eq!(error.code, "internal_error", "{error:?}");
        assert_eq!(capability_count(&fixture).await, before);
        sqlx::query("ALTER TABLE card_scope_hidden RENAME TO card")
            .execute(&fixture.pg.super_pool)
            .await
            .expect("restore card");
    }

    // (c) Project-request-subject scope read database failure.
    {
        let fixture = fixture().await;
        let (_conversation, turn_id) = insert_conversation_turn(
            &fixture,
            Some("project_request"),
            Some(Uuid::now_v7()),
            None,
        )
        .await;
        let before = capability_count(&fixture).await;
        sqlx::query("ALTER TABLE project_request RENAME TO project_request_scope_hidden")
            .execute(&fixture.pg.super_pool)
            .await
            .expect("hide project_request");
        let error = call_turn(&fixture, turn_id, "capabilities.create", probe(72), None)
            .await
            .expect_err("a project request scope read failure fails closed");
        assert_eq!(error.status, 500, "{error:?}");
        assert_eq!(error.code, "internal_error", "{error:?}");
        assert_eq!(capability_count(&fixture).await, before);
        sqlx::query("ALTER TABLE project_request_scope_hidden RENAME TO project_request")
            .execute(&fixture.pg.super_pool)
            .await
            .expect("restore project_request");
    }
}
