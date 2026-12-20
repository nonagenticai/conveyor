//! S2 unit 2.1 — seat-bound conversation turns.
//!
//! A conversation bound to a position seat compiles from the seat's release (recipe, model,
//! knowledge pins) with no `run` row, records the compiled identity in `inference_call`, and runs
//! tools as the seat's agent principal over the intersected action surface. An unbound or
//! non-conversational seat is refused with its distinct code and is never answered by the generic
//! copilot; a seat-less conversation keeps the old compile.
//!
//! `cargo test -p conveyor-api --test copilot_seat`.

#[path = "copilot/mod.rs"]
mod copilot;

use conveyor_domain::TenantId;
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store::actions::{NewDepartment, department_create};
use conveyor_store::copilot::{
    CopilotStoreError, NewConversation, SeatError, conversational_positions_tx,
    insert_conversation_tx, resolve_conversation_seat_tx,
};
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx,
    job_create_tx, job_release_publish_tx,
};
use conveyor_store::positions::{NewPosition, position_create_tx};
use conveyor_store::process::{NewProcess, create_draft_tx};
use serde_json::{Value, json};
use uuid::Uuid;

/// The dev-authenticator bearer for `alice` in the seeded `dev-a` tenant.
const TOKEN: &str = "dev:alice";

/// One tenant with a project, a conversational seat whose release pins `agent@1` / `release-model`
/// with a read grant, plus a procedure seat and an unbound (draft-binding) seat.
struct Fixture {
    pg: copilot::support::Pg,
    tenant: TenantId,
    tenant_id: Uuid,
    user_id: Uuid,
    project: Uuid,
    /// The seat position a conversation is bound to.
    conversational: Uuid,
    /// A position whose active binding is a procedure executor.
    procedure: Uuid,
    /// A position whose binding is still a draft (no active binding).
    unbound: Uuid,
    /// The minted `app_user` principal of the seat's capability agent.
    agent_principal: Uuid,
}

async fn create_position(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    title: &str,
    job_id: Uuid,
    binding_id: Uuid,
    holder_user_id: Uuid,
    parent_position_id: Option<Uuid>,
) -> Uuid {
    position_create_tx(
        conn,
        tenant,
        &NewPosition {
            chain: "change".to_owned(),
            scope_kind: "tenant".to_owned(),
            department_id: None,
            portfolio_id: None,
            value_stream_id: None,
            programme_id: None,
            tranche_id: None,
            project_id: None,
            team_id: None,
            work_package_id: None,
            capability_id: None,
            job_id: Some(job_id),
            parent_position_id,
            holder_user_id: Some(holder_user_id),
            binding_id: Some(binding_id),
            title: title.to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("create position")
    .id
}

async fn fixture() -> Fixture {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = seeded.tenant;

    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, description)
         VALUES ($1, 'CONV', 'Conversations', 'A project the seat discusses')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("project");

    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label) VALUES ($1, 'delivery', 'Delivery')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("capability");
    let allowed_actions: Vec<String> = ["positions.list", "cards.get", "cards.list"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    // The release's `prompt_recipe` and `model_ref` override the agent row's, which is what the
    // seat compile and the model call must use. The agent row's `prompt_ref` stays `copilot_system@1`
    // so a fallback to the generic recipe would be visible.
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, params,
              allowed_actions, max_iterations, timeout_secs)
         VALUES ($1, $2, 'implementation', 'tool_agent', 'active', 'agent-model',
                 'copilot_system@1', $3, $4, 12, 300)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(capability)
    .bind(json!({"role": "Programme manager role text"}))
    .bind(allowed_actions)
    .fetch_one(&pg.super_pool)
    .await
    .expect("capability agent");
    let mut principal_tx = conveyor_store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the agent principal");
    let agent_principal = conveyor_store::identity::ensure_agent_principal_tx(
        &mut principal_tx,
        tenant,
        "implementation",
    )
    .await
    .expect("mint the agent principal");
    principal_tx
        .commit()
        .await
        .expect("commit the agent principal");

    let mut tx = conveyor_store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scoped tx");
    let industry = industry_create_tx(
        &mut tx,
        tenant,
        &NewIndustry {
            key: "software".to_owned(),
            name: "Software".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("industry");
    let department = department_create(
        &mut tx,
        tenant,
        &NewDepartment {
            name: "delivery",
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
            job_key: "conversation_seat".to_owned(),
            industry_id: industry.id,
            family: "engineering".to_owned(),
            title: "Conversation seat".to_owned(),
            status: "active".to_owned(),
            definition: json!({
                "job_key": "conversation_seat",
                "title": "Conversation seat",
                "charter": "Answer questions from the seat's subject with evidence.",
                "authority": "read the conversation's subject; propose writes",
                "model_ref": "release-model",
                "prompt_recipe": "agent@1",
                "grants": [
                    {"op": "positions.list", "max_side_effect": "read"},
                    {"op": "cards.get", "max_side_effect": "read"},
                    {"op": "cards.list", "max_side_effect": "read"}
                ],
                "limits": {"max_iterations": 8, "timeout_secs": 120}
            }),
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
    let registry = Registry::builtin();
    let conversational_binding = job_binding_create_tx(
        &mut tx,
        tenant,
        &NewBinding {
            job_id: job.id,
            release_id: release.id,
            executor_kind: ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(agent),
            capability_id: None,
            meta: json!({}),
            status: BindingStatus::Active,
        },
        &registry,
    )
    .await
    .expect("conversational binding");
    let draft_binding = job_binding_create_tx(
        &mut tx,
        tenant,
        &NewBinding {
            job_id: job.id,
            release_id: release.id,
            executor_kind: ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(agent),
            capability_id: None,
            meta: json!({}),
            status: BindingStatus::Draft,
        },
        &registry,
    )
    .await
    .expect("draft binding");
    let process = create_draft_tx(
        &mut tx,
        tenant,
        &NewProcess {
            key: "seat_conversation_procedure".to_owned(),
            title: "Seat conversation procedure".to_owned(),
            description: String::new(),
            card_type_id: None,
            list_kind: None,
            project_type_id: None,
            outputs: json!([]),
            capability_id: None,
            owner_user_id: None,
        },
    )
    .await
    .expect("process");
    let procedure_binding = job_binding_create_tx(
        &mut tx,
        tenant,
        &NewBinding {
            job_id: job.id,
            release_id: release.id,
            executor_kind: ExecutorKind::procedure(),
            process_id: Some(process.id),
            capability_agent_id: None,
            capability_id: None,
            meta: json!({}),
            status: BindingStatus::Active,
        },
        &registry,
    )
    .await
    .expect("procedure binding");

    let conversational = create_position(
        &mut tx,
        tenant,
        "Programme manager",
        job.id,
        conversational_binding.id,
        seeded.user_id,
        None,
    )
    .await;
    // `uq_position` is unique on (tenant, chain, scope, job, parent); the three seats share one
    // job and tenant scope, so distinct parent edges keep them distinct rows.
    let procedure = create_position(
        &mut tx,
        tenant,
        "Procedure seat",
        job.id,
        procedure_binding.id,
        seeded.user_id,
        Some(conversational),
    )
    .await;
    let unbound = create_position(
        &mut tx,
        tenant,
        "Unbound seat",
        job.id,
        draft_binding.id,
        seeded.user_id,
        Some(procedure),
    )
    .await;
    tx.commit().await.expect("commit fixture");

    Fixture {
        pg,
        tenant,
        tenant_id: seeded.tenant_id,
        user_id: seeded.user_id,
        project,
        conversational,
        procedure,
        unbound,
        agent_principal,
    }
}

/// Insert a conversation through the store (subject + seat are validated there).
async fn conversation(
    fixture: &Fixture,
    subject_kind: Option<&str>,
    subject_id: Option<Uuid>,
    position_id: Option<Uuid>,
) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&fixture.pg.runtime, fixture.tenant)
        .await
        .expect("scope the conversation insert");
    let row = insert_conversation_tx(
        &mut tx,
        fixture.tenant,
        &NewConversation {
            user_id: Some(fixture.user_id),
            project_id: None,
            subject_kind: subject_kind.map(str::to_owned),
            subject_id,
            position_id,
            title: "Seat conversation".to_owned(),
        },
    )
    .await
    .expect("insert conversation");
    tx.commit().await.expect("commit conversation");
    row.id
}

/// Insert a conversation naming a seat directly, bypassing create-time seat validation (a seat
/// whose binding was retired after creation, or one that is not conversational).
async fn raw_conversation(fixture: &Fixture, position_id: Option<Uuid>) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO conversation (tenant_id, user_id, position_id, title)
         VALUES ($1, $2, $3, 'Seat conversation') RETURNING id",
    )
    .bind(fixture.tenant_id)
    .bind(fixture.user_id)
    .bind(position_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("insert raw conversation")
}

/// The copilot `inference_call` rows for one tenant, oldest first:
/// `(prompt_ref, prompt_version, prompt_sha256, model)`.
async fn inference_calls(
    fixture: &Fixture,
) -> Vec<(Option<String>, Option<String>, Option<String>, String)> {
    sqlx::query_as(
        "SELECT prompt_ref, prompt_version, prompt_sha256, model
           FROM inference_call
          WHERE tenant_id = $1 AND caller_kind = 'copilot'
          ORDER BY created_at, id",
    )
    .bind(fixture.tenant_id)
    .fetch_all(&fixture.pg.super_pool)
    .await
    .expect("the copilot inference ledger rows")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_seat_turn_compiles_from_the_seat_release_and_records_the_identity() {
    let fx = fixture().await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;

    let conversation = conversation(
        &fx,
        Some("project"),
        Some(fx.project),
        Some(fx.conversational),
    )
    .await;

    // The expected identity is the seat compile itself (release recipe + subject facts).
    let seat = {
        let mut tx = conveyor_store::begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the seat read");
        let seat = resolve_conversation_seat_tx(&mut tx, fx.tenant, fx.conversational)
            .await
            .expect("resolve the seat");
        tx.commit().await.expect("commit the seat read");
        seat
    };
    assert_eq!(seat.effective_prompt_ref(), Some("agent@1"));
    assert_eq!(seat.effective_model_ref(), "release-model");
    let expected =
        conveyor_actions::prompt::compile_for_seat(&fx.pg.runtime, fx.tenant, conversation, &seat)
            .await
            .expect("the seat release compiles");
    assert!(
        expected
            .prompt
            .text
            .contains("project: Conversations (CONV)"),
        "the project subject renders: {}",
        expected.prompt.text
    );
    assert!(
        expected
            .prompt
            .text
            .contains("role: Programme manager role text"),
        "the seat's role renders: {}",
        expected.prompt.text
    );

    model.text("hello from the seat");
    let (status, body) = copilot::turn(&running, TOKEN, conversation, "hi").await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["turn"]["meta"]["status"], "completed", "{body}");

    let calls = inference_calls(&fx).await;
    assert_eq!(calls.len(), 1, "one model round: {calls:?}");
    let (prompt_ref, prompt_version, prompt_sha256, model_name) = &calls[0];
    assert_eq!(prompt_ref.as_deref(), Some("agent@1"));
    assert_eq!(prompt_version.as_deref(), Some("1"));
    assert_eq!(
        prompt_sha256.as_deref(),
        Some(expected.prompt.sha256.as_str()),
        "the ledger records the seat release's compiled hash"
    );
    assert_eq!(
        model_name.as_str(),
        "release-model",
        "the model call carries the release's model pin"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_seat_turn_runs_a_granted_tool_as_the_agent_principal() {
    let fx = fixture().await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;
    let conversation = conversation(
        &fx,
        Some("project"),
        Some(fx.project),
        Some(fx.conversational),
    )
    .await;

    // Round 1 asks for a granted read tool; round 2 completes the turn.
    model.tool_call("positions_list", json!({}));
    model.text("done");
    let (status, body) = copilot::turn(&running, TOKEN, conversation, "list the seats").await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["turn"]["meta"]["status"], "completed", "{body}");
    let tool_calls = body["turn"]["meta"]["tool_calls"]
        .as_array()
        .expect("tool calls");
    assert_eq!(tool_calls.len(), 1, "{tool_calls:?}");
    assert_eq!(tool_calls[0]["action"], "positions.list", "{tool_calls:?}");
    assert_eq!(tool_calls[0]["outcome"], "ok", "{tool_calls:?}");

    assert_eq!(
        copilot::invocations(&fx.pg, fx.tenant_id, "positions.list").await,
        1,
        "the granted read tool ran once"
    );
    let actor_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT actor_id FROM action_invocation
          WHERE tenant_id = $1 AND action = 'positions.list'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(fx.tenant_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the tool invocation row");
    assert_eq!(
        actor_id,
        Some(fx.agent_principal),
        "the tool ran as the seat agent's principal, not the human caller"
    );

    let calls = inference_calls(&fx).await;
    assert_eq!(calls.len(), 2, "two model rounds: {calls:?}");
    assert!(
        calls
            .iter()
            .all(|(_, _, _, model)| model.as_str() == "release-model"),
        "every model round carries the seat model pin: {calls:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unbound_or_non_conversational_seat_is_refused_with_its_distinct_code() {
    let fx = fixture().await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;

    // An unbound seat (its binding is a draft).
    let unbound = raw_conversation(&fx, Some(fx.unbound)).await;
    let (status, body) = copilot::turn(&running, TOKEN, unbound, "hi").await;
    assert_eq!(status, 409, "seat_not_bound: {body}");
    assert_eq!(body["type"], "seat_not_bound", "{body}");

    // A procedure seat cannot converse.
    let procedure = raw_conversation(&fx, Some(fx.procedure)).await;
    let (status, body) = copilot::turn(&running, TOKEN, procedure, "hi").await;
    assert_eq!(status, 422, "seat_not_conversational: {body}");
    assert_eq!(body["type"], "seat_not_conversational", "{body}");

    assert_eq!(
        model.hits(),
        0,
        "a refused seat is never answered by the generic copilot"
    );
    let rows: Vec<Value> = sqlx::query_scalar(
        "SELECT meta FROM conversation_turn
          WHERE tenant_id = $1 AND role = 'assistant'
          ORDER BY created_at",
    )
    .bind(fx.tenant_id)
    .fetch_all(&fx.pg.super_pool)
    .await
    .expect("the assistant turns");
    assert_eq!(rows.len(), 2, "{rows:?}");
    let mut kinds: Vec<&str> = rows
        .iter()
        .map(|meta| {
            assert_eq!(meta["status"], "failed", "{meta}");
            meta["error"]["type"].as_str().expect("the error type")
        })
        .collect();
    kinds.sort_unstable();
    assert_eq!(
        kinds,
        vec![
            "/problems/seat_not_bound",
            "/problems/seat_not_conversational"
        ],
        "{rows:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_inactive_capability_agent_seat_is_refused_not_bound() {
    let fx = fixture().await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;

    let active_seat = {
        let mut tx = conveyor_store::begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the seat read");
        let seat = resolve_conversation_seat_tx(&mut tx, fx.tenant, fx.conversational)
            .await
            .expect("the active seat resolves");
        tx.commit().await.expect("commit the seat read");
        seat
    };
    let agent_id = active_seat.capability_agent_id;

    // A conversation naming the seat is inserted raw so the refusal is proved on the turn path
    // even after the agent leaves the active state (the create path is checked per status below).
    for status in ["draft", "retired"] {
        sqlx::query("UPDATE capability_agent SET status = $2 WHERE tenant_id = $1 AND id = $3")
            .bind(fx.tenant_id)
            .bind(status)
            .bind(agent_id)
            .execute(&fx.pg.super_pool)
            .await
            .expect("flip the agent status");

        // Direct resolution refuses with `seat_not_bound`, naming the agent and its status.
        let mut tx = conveyor_store::begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the seat read");
        let error = resolve_conversation_seat_tx(&mut tx, fx.tenant, fx.conversational)
            .await
            .expect_err("an inactive capability agent is not a conversational seat");
        tx.rollback().await.expect("rollback the seat read");
        match error {
            SeatError::NotBound {
                position_id,
                detail,
            } => {
                assert_eq!(position_id, fx.conversational);
                assert!(
                    detail.contains(&agent_id.to_string()) && detail.contains(status),
                    "the refusal names agent {agent_id} and its {status} status: {detail}"
                );
            }
            other => panic!("expected seat_not_bound for a {status} agent, got {other:?}"),
        }

        // Creating a conversation bound to the seat is refused at create time.
        let mut tx = conveyor_store::begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the refused create");
        let created = insert_conversation_tx(
            &mut tx,
            fx.tenant,
            &NewConversation {
                user_id: Some(fx.user_id),
                project_id: None,
                subject_kind: None,
                subject_id: None,
                position_id: Some(fx.conversational),
                title: "Refused seat".to_owned(),
            },
        )
        .await;
        tx.rollback().await.expect("rollback the refused create");
        assert!(
            matches!(
                created,
                Err(CopilotStoreError::SeatNotReceivable(
                    SeatError::NotBound { .. }
                ))
            ),
            "a {status} agent seat refuses creation: {created:?}"
        );

        // The askable roster never lists a seat the resolver would refuse.
        let mut tx = conveyor_store::begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the roster read");
        let roster = conversational_positions_tx(&mut tx, fx.tenant)
            .await
            .expect("the roster");
        tx.commit().await.expect("commit the roster read");
        assert!(
            roster
                .iter()
                .all(|agent| agent.position_id != fx.conversational),
            "a {status} agent seat is not on the roster: {roster:?}"
        );

        // A seat turn on a conversation naming the seat keeps the stable `seat_not_bound` code
        // and is never answered by the generic copilot.
        let conversation = raw_conversation(&fx, Some(fx.conversational)).await;
        let (code, body) = copilot::turn(&running, TOKEN, conversation, "hi").await;
        assert_eq!(code, 409, "seat_not_bound: {body}");
        assert_eq!(body["type"], "seat_not_bound", "{body}");
        let detail = body["detail"].as_str().unwrap_or_default();
        assert!(
            detail.contains(&agent_id.to_string()) && detail.contains(status),
            "the turn refusal names the agent and its {status} status: {detail}"
        );
    }

    // Restoring the agent to `active` resolves the same seat again (active unchanged).
    sqlx::query("UPDATE capability_agent SET status = 'active' WHERE tenant_id = $1 AND id = $2")
        .bind(fx.tenant_id)
        .bind(agent_id)
        .execute(&fx.pg.super_pool)
        .await
        .expect("restore the agent status");
    let mut tx = conveyor_store::begin_scoped(&fx.pg.runtime, fx.tenant)
        .await
        .expect("scope the restored seat read");
    let restored = resolve_conversation_seat_tx(&mut tx, fx.tenant, fx.conversational)
        .await
        .expect("the restored active seat resolves");
    tx.commit().await.expect("commit the restored seat read");
    assert_eq!(restored.capability_agent_id, agent_id);
    assert_eq!(
        model.hits(),
        0,
        "a refused seat is never answered by the generic copilot"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closed_position_seat_is_refused_not_bound() {
    let fx = fixture().await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;

    // Close the position that holds the active conversational binding.
    sqlx::query("UPDATE position SET status = 'closed' WHERE tenant_id = $1 AND id = $2")
        .bind(fx.tenant_id)
        .bind(fx.conversational)
        .execute(&fx.pg.super_pool)
        .await
        .expect("close the seat position");

    // Direct resolution refuses with `seat_not_bound`, naming the position and its closed status.
    let mut tx = conveyor_store::begin_scoped(&fx.pg.runtime, fx.tenant)
        .await
        .expect("scope the seat read");
    let error = resolve_conversation_seat_tx(&mut tx, fx.tenant, fx.conversational)
        .await
        .expect_err("a closed position is not a conversational seat");
    tx.rollback().await.expect("rollback the seat read");
    match error {
        SeatError::NotBound {
            position_id,
            detail,
        } => {
            assert_eq!(position_id, fx.conversational);
            assert!(
                detail.contains(&fx.conversational.to_string())
                    && detail.contains("closed")
                    && detail.contains("not open or active"),
                "the refusal names the closed position and its status: {detail}"
            );
        }
        other => panic!("expected seat_not_bound for a closed position, got {other:?}"),
    }

    // Creating a conversation bound to the closed seat is refused at create time (422).
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            "/api/copilot/conversations",
            Some(TOKEN),
            &[],
            Some(json!({
                "position_id": fx.conversational,
                "title": "Refused closed seat",
            })),
        )
        .await;
    assert_eq!(status, 422, "seat_not_bound: {body}");
    assert_eq!(body["type"], "seat_not_bound", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&fx.conversational.to_string()) && detail.contains("closed"),
        "the create refusal names the closed position: {detail}"
    );

    // The store path also classifies the closed seat as `seat_not_bound`.
    let mut tx = conveyor_store::begin_scoped(&fx.pg.runtime, fx.tenant)
        .await
        .expect("scope the refused create");
    let created = insert_conversation_tx(
        &mut tx,
        fx.tenant,
        &NewConversation {
            user_id: Some(fx.user_id),
            project_id: None,
            subject_kind: None,
            subject_id: None,
            position_id: Some(fx.conversational),
            title: "Refused closed seat".to_owned(),
        },
    )
    .await;
    tx.rollback().await.expect("rollback the refused create");
    assert!(
        matches!(
            created,
            Err(CopilotStoreError::SeatNotReceivable(
                SeatError::NotBound { .. }
            ))
        ),
        "a closed seat refuses creation: {created:?}"
    );

    // The askable roster never lists a closed seat.
    let mut tx = conveyor_store::begin_scoped(&fx.pg.runtime, fx.tenant)
        .await
        .expect("scope the roster read");
    let roster = conversational_positions_tx(&mut tx, fx.tenant)
        .await
        .expect("the roster");
    tx.commit().await.expect("commit the roster read");
    assert!(
        roster
            .iter()
            .all(|agent| agent.position_id != fx.conversational),
        "a closed seat is not on the roster: {roster:?}"
    );

    // A seat turn on a conversation naming the closed seat keeps the stable `seat_not_bound` code
    // (409) and is never answered by the generic copilot.
    let conversation = raw_conversation(&fx, Some(fx.conversational)).await;
    let (code, body) = copilot::turn(&running, TOKEN, conversation, "hi").await;
    assert_eq!(code, 409, "seat_not_bound: {body}");
    assert_eq!(body["type"], "seat_not_bound", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&fx.conversational.to_string()) && detail.contains("closed"),
        "the turn refusal names the closed position: {detail}"
    );
    assert_eq!(
        model.hits(),
        0,
        "a refused seat is never answered by the generic copilot"
    );

    // Reopening the seat restores resolution (the closed state was the only refusal).
    sqlx::query("UPDATE position SET status = 'open' WHERE tenant_id = $1 AND id = $2")
        .bind(fx.tenant_id)
        .bind(fx.conversational)
        .execute(&fx.pg.super_pool)
        .await
        .expect("reopen the seat position");
    let mut tx = conveyor_store::begin_scoped(&fx.pg.runtime, fx.tenant)
        .await
        .expect("scope the restored seat read");
    let restored = resolve_conversation_seat_tx(&mut tx, fx.tenant, fx.conversational)
        .await
        .expect("the reopened seat resolves");
    tx.commit().await.expect("commit the restored seat read");
    assert_eq!(restored.position_id, fx.conversational);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_seat_turn_attributes_the_terminal_meta_to_the_conversation_position() {
    let fx = fixture().await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;

    let seated = conversation(
        &fx,
        Some("project"),
        Some(fx.project),
        Some(fx.conversational),
    )
    .await;
    let conversation_position: Option<Uuid> =
        sqlx::query_scalar("SELECT position_id FROM conversation WHERE tenant_id = $1 AND id = $2")
            .bind(fx.tenant_id)
            .bind(seated)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("the seated conversation's position");
    assert_eq!(conversation_position, Some(fx.conversational));

    model.text("hello from the seat");
    let (status, body) = copilot::turn(&running, TOKEN, seated, "hi").await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["turn"]["meta"]["status"], "completed", "{body}");
    assert_eq!(
        body["turn"]["meta"]["position_id"],
        json!(conversation_position),
        "the terminal turn is attributed to the conversation's seat: {body}"
    );
    let turn_id: Uuid = body["turn"]["id"]
        .as_str()
        .expect("turn id")
        .parse()
        .expect("uuid");
    let stored = copilot::turn_meta(&fx.pg, turn_id).await;
    assert_eq!(stored["position_id"], json!(fx.conversational), "{stored}");

    // A seat-less conversation's terminal turn carries no position attribution.
    let plain = conversation(&fx, None, None, None).await;
    model.text("plain answer");
    let (status, body) = copilot::turn(&running, TOKEN, plain, "hi").await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["turn"]["meta"]["status"], "completed", "{body}");
    assert!(
        body["turn"]["meta"].get("position_id").is_none(),
        "a seat-less conversation leaves position_id absent: {body}"
    );
    let turn_id: Uuid = body["turn"]["id"]
        .as_str()
        .expect("turn id")
        .parse()
        .expect("uuid");
    let stored = copilot::turn_meta(&fx.pg, turn_id).await;
    assert!(
        stored.get("position_id").is_none(),
        "a seat-less conversation stores no position_id: {stored}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_tool_outside_the_seat_grants_is_refused_and_never_invoked() {
    let fx = fixture().await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;
    let conversation = conversation(
        &fx,
        Some("project"),
        Some(fx.project),
        Some(fx.conversational),
    )
    .await;

    // `cards.move` is not in the seat's allowed actions or the release's grants.
    model.tool_call(
        "cards_move",
        json!({"card_id": Uuid::now_v7(), "list_id": Uuid::now_v7()}),
    );
    let (status, body) = copilot::turn(&running, TOKEN, conversation, "move a card").await;
    assert_eq!(status, 201, "the refused turn is recorded: {body}");
    assert_eq!(body["turn"]["meta"]["status"], "refused", "{body}");
    assert_eq!(
        body["turn"]["meta"]["error"]["type"], "/problems/copilot-refused",
        "{body}"
    );
    let detail = body["turn"]["meta"]["error"]["detail"]
        .as_str()
        .expect("the refusal detail");
    assert!(
        detail.contains("cards_move"),
        "the refusal names the tool: {detail}"
    );
    assert_eq!(
        copilot::invocations(&fx.pg, fx.tenant_id, "cards.move").await,
        0,
        "a tool outside the intersection is never invoked"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_seat_less_conversation_keeps_the_generic_copilot_compile() {
    let fx = fixture().await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;
    let conversation = conversation(&fx, None, None, None).await;

    let compiled =
        conveyor_actions::prompt::compile_for_audit(&fx.pg.runtime, fx.tenant, "copilot_system@1")
            .await
            .expect("the seeded copilot recipe compiles");

    model.text("plain copilot answer");
    let (status, body) = copilot::turn(&running, TOKEN, conversation, "hi").await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["turn"]["meta"]["status"], "completed", "{body}");

    let calls = inference_calls(&fx).await;
    assert_eq!(calls.len(), 1, "{calls:?}");
    let (prompt_ref, prompt_version, prompt_sha256, _) = &calls[0];
    assert_eq!(prompt_ref.as_deref(), Some("copilot_system@1"));
    assert_eq!(prompt_version.as_deref(), Some("1"));
    assert_eq!(prompt_sha256.as_deref(), Some(compiled.sha256.as_str()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_queued_seat_turn_resolves_its_seat_on_drain() {
    let fx = fixture().await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;
    let conversation = conversation(
        &fx,
        Some("project"),
        Some(fx.project),
        Some(fx.conversational),
    )
    .await;

    model.text("drained seat answer");
    let (status, body) = copilot::turn_async(&running, TOKEN, conversation, "hi").await;
    assert_eq!(status, 202, "{body}");
    let turn_id: Uuid = body["turn_id"]
        .as_str()
        .expect("turn id")
        .parse()
        .expect("uuid");

    // The queued payload carries no seat; the drain re-reads the conversation and resolves it.
    conveyor_api::copilot::turns::drain(
        &running.state.pool,
        &running.state.config.app_key,
        fx.tenant,
        &json!({ "turn_id": turn_id, "conversation_id": conversation }),
    )
    .await
    .expect("the seat turn drains");

    let meta = copilot::turn_meta(&fx.pg, turn_id).await;
    assert_eq!(meta["status"], "completed", "{meta}");
    assert_eq!(
        meta["position_id"],
        json!(fx.conversational),
        "the drained terminal turn is attributed to the conversation's seat: {meta}"
    );
    let calls = inference_calls(&fx).await;
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].0.as_deref(), Some("agent@1"));
    assert_eq!(calls[0].1.as_deref(), Some("1"));
    assert_eq!(calls[0].3, "release-model");
}
