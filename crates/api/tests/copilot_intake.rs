//! S4.3 — the manager intake flow (W1): seat conversation → `surfaces.show` intake surface →
//! `intake.submit` → `project_requests.update` as the signed-in caller → approve → promote to a
//! programme (with its autonomy ceiling), plus the refusals a bad or unauthorised submit meets.
//!
//! `cargo test -p conveyor-api --test copilot_intake`.

use crate::copilot;

use conveyor_domain::TenantId;
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store::actions::{NewDepartment, department_create};
use conveyor_store::copilot::{NewConversation, NewTurn, append_turn_tx, insert_conversation_tx};
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx,
    job_create_tx, job_release_publish_tx,
};
use conveyor_store::positions::{NewPosition, position_create_tx};
use reqwest::Method;
use serde_json::{Value, json};
use uuid::Uuid;

/// The dev-authenticator bearer for `alice` in the seeded `dev-a` tenant.
const TOKEN: &str = "dev:alice";

/// One tenant with the catalogue, a conversational seat whose release pins `agent@1` with a
/// `surfaces.show` read grant, and the seat's minted agent principal.
struct Fixture {
    pg: copilot::support::Pg,
    tenant: TenantId,
    tenant_id: Uuid,
    user_id: Uuid,
    /// The seat position a conversation is bound to.
    seat: Uuid,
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
            parent_position_id: None,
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
    copilot::catalogue(&pg).await;
    let tenant = seeded.tenant;

    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status) VALUES ($1, 'delivery', 'Delivery', 'active')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("capability");
    let allowed_actions: Vec<String> = ["surfaces.show"].into_iter().map(str::to_owned).collect();
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, params,
              allowed_actions, max_iterations, timeout_secs)
         VALUES ($1, $2, 'intake_manager', 'tool_agent', 'active', 'agent-model',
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
        "intake_manager",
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
                "charter": "Run the intake conversation for the conversation's project_request subject.",
                "authority": "show the intake surface; propose writes",
                "model_ref": "release-model",
                "prompt_recipe": "agent@1",
                "grants": [
                    {"op": "surfaces.show", "max_side_effect": "read"}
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
    let binding = job_binding_create_tx(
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
    let seat = create_position(
        &mut tx,
        tenant,
        "Programme manager",
        job.id,
        binding.id,
        seeded.user_id,
    )
    .await;
    tx.commit().await.expect("commit fixture");

    Fixture {
        pg,
        tenant,
        tenant_id: seeded.tenant_id,
        user_id: seeded.user_id,
        seat,
        agent_principal,
    }
}

/// A fresh draft `project_request` in the seeded tenant, with every intake field unset.
async fn insert_project_request(pg: &copilot::support::Pg, tenant_id: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project_request (tenant_id, external_ref, external_origin, payload)
         VALUES ($1, $2, 'test', $3)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("REQ-{}", Uuid::now_v7().simple()))
    .bind(json!({"title": "Customer portal"}))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert project_request")
}

/// A conversation owned by `user_id`, anchored to `request_id`, whose latest turn carries the
/// `intake` surface pointer (the transport re-emits the document from the live row).
async fn pointed_conversation(
    fx: &Fixture,
    user_id: Uuid,
    request_id: Uuid,
    surface_id: &str,
) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&fx.pg.runtime, fx.tenant)
        .await
        .expect("scope conversation insert");
    let row = insert_conversation_tx(
        &mut tx,
        fx.tenant,
        &NewConversation {
            user_id: Some(user_id),
            project_id: None,
            subject_kind: Some("project_request".to_owned()),
            subject_id: Some(request_id),
            position_id: None,
            title: "Intake conversation".to_owned(),
        },
    )
    .await
    .expect("insert conversation");
    append_turn_tx(
        &mut tx,
        fx.tenant,
        &NewTurn {
            conversation_id: row.id,
            role: "assistant".to_owned(),
            body: "Here is the intake surface.".to_owned(),
            meta: json!({
                "status": "completed",
                "surface": {
                    "surface_id": surface_id,
                    "kind": "intake",
                    "subject_kind": "project_request",
                    "subject_id": request_id,
                }
            }),
            trace_id: None,
        },
    )
    .await
    .expect("append the pointer turn");
    tx.commit().await.expect("commit conversation");
    row.id
}

async fn post_action(
    running: &copilot::support::Running,
    token: &str,
    conversation: Uuid,
    mut body: Value,
) -> (u16, Value) {
    if let Some(object) = body.as_object_mut()
        && !object.contains_key("timestamp")
    {
        object.insert(
            "timestamp".to_owned(),
            Value::String(chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)),
        );
    }
    running
        .http(
            Method::POST,
            &format!("/api/copilot/conversations/{conversation}/surface/actions"),
            Some(token),
            &[],
            Some(body),
        )
        .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_seat_intake_flow_submits_updates_approves_and_promotes_to_a_programme() {
    let fx = fixture().await;
    let request_id = insert_project_request(&fx.pg, fx.tenant_id).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;

    // A conversation bound to the seat and anchored to the project_request subject.
    let (status, created) = running
        .http(
            Method::POST,
            "/api/copilot/conversations",
            Some(TOKEN),
            &[],
            Some(json!({
                "title": "Customer portal intake",
                "subject_kind": "project_request",
                "subject_id": request_id,
                "position_id": fx.seat,
            })),
        )
        .await;
    assert_eq!(status, 201, "create seat conversation: {created}");
    let conversation =
        Uuid::parse_str(created["id"].as_str().expect("id")).expect("conversation uuid");

    let seat = {
        let mut tx = conveyor_store::begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the seat read");
        let seat =
            conveyor_store::copilot::resolve_conversation_seat_tx(&mut tx, fx.tenant, fx.seat)
                .await
                .expect("resolve the seat");
        tx.commit().await.expect("commit the seat read");
        seat
    };

    // The seat prompt renders the live project_request subject block (initial unset values).
    let before =
        conveyor_actions::prompt::compile_for_seat(&fx.pg.runtime, fx.tenant, conversation, &seat)
            .await
            .expect("the seat prompt compiles");
    assert!(
        before
            .prompt
            .text
            .contains(&format!("project_request:{request_id}")),
        "the request block names the subject: {}",
        before.prompt.text
    );
    assert!(
        before.prompt.text.contains("objective: (unset)"),
        "{}",
        before.prompt.text
    );
    assert!(
        before.prompt.text.contains("stage: opened"),
        "{}",
        before.prompt.text
    );

    // The seat's model shows the intake surface for the project_request subject.
    let surface_id = format!("intake:project_request:{request_id}");
    model.tool_call(
        "surfaces_show",
        json!({
            "kind": "intake",
            "subject_kind": "project_request",
            "subject_id": request_id,
        }),
    );
    model.text("Here is the intake surface.");
    let (status, body) =
        copilot::turn(&running, TOKEN, conversation, "let's scope the request").await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["turn"]["meta"]["status"], "completed", "{body}");
    assert_eq!(
        body["turn"]["meta"]["surface"]["surface_id"], surface_id,
        "{body}"
    );
    let tool_calls = body["turn"]["meta"]["tool_calls"]
        .as_array()
        .expect("tool calls");
    assert!(
        tool_calls
            .iter()
            .any(|call| call["action"] == "surfaces.show" && call["outcome"] == "ok"),
        "{tool_calls:?}"
    );
    let actor: Option<Uuid> = sqlx::query_scalar(
        "SELECT actor_id FROM action_invocation
          WHERE tenant_id = $1 AND action = 'surfaces.show'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(fx.tenant_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the surfaces.show invocation");
    assert_eq!(
        actor,
        Some(fx.agent_principal),
        "the seat tool ran as the agent principal"
    );

    // The requester submits the full intake form.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "submit",
            "source_component_id": "submit",
            "context": {
                "objective": "Launch the customer portal",
                "size_estimate": ["l"],
                "complexity": ["moderate"],
                "autonomy": ["approval"],
                "outputs": [
                    {"name": "Business case", "selected": true},
                    {"name": "Delivery plan", "selected": true},
                    {"name": "Dropped output", "selected": false}
                ],
                "stage": "clarifying"
            }
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["surface_id"], surface_id, "{body}");
    assert_eq!(body["action"], "submit", "{body}");
    assert_eq!(body["result"], "decision", "{body}");
    let request = &body["project_request"];
    assert_eq!(request["id"], json!(request_id.to_string()), "{body}");
    assert_eq!(request["status"], "draft", "{body}");
    assert_eq!(request["objective"], "Launch the customer portal", "{body}");
    assert_eq!(request["size_estimate"], "l", "{body}");
    assert_eq!(request["complexity"], "moderate", "{body}");
    assert_eq!(request["autonomy"], "approval", "{body}");
    assert_eq!(request["stage"], "proposed", "{body}");
    assert_eq!(
        request["outputs"],
        json!([
            {"title": "Business case", "note": ""},
            {"title": "Delivery plan", "note": ""}
        ]),
        "{body}"
    );
    assert_eq!(request["version"], 2, "{body}");

    // The update ran once as the signed-in caller, never as the seat's agent principal.
    assert_eq!(
        copilot::invocations(&fx.pg, fx.tenant_id, "project_requests.update").await,
        1
    );
    let update_actor: Option<Uuid> = sqlx::query_scalar(
        "SELECT actor_id FROM action_invocation
          WHERE tenant_id = $1 AND action = 'project_requests.update'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(fx.tenant_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the update invocation");
    assert_eq!(
        update_actor,
        Some(fx.user_id),
        "the update is invoked as the signed-in caller"
    );

    // The stored row carries the submitted fields.
    let (objective, size_estimate, complexity, autonomy, stage, status_col): (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        String,
        String,
    ) = sqlx::query_as(
        "SELECT objective, size_estimate, complexity, autonomy, stage, status
           FROM project_request WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.tenant_id)
    .bind(request_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("read the updated request");
    assert_eq!(objective.as_deref(), Some("Launch the customer portal"));
    assert_eq!(size_estimate.as_deref(), Some("l"));
    assert_eq!(complexity.as_deref(), Some("moderate"));
    assert_eq!(autonomy.as_deref(), Some("approval"));
    assert_eq!(stage, "proposed");
    assert_eq!(status_col, "draft");

    // The seat prompt now renders the live values.
    let after =
        conveyor_actions::prompt::compile_for_seat(&fx.pg.runtime, fx.tenant, conversation, &seat)
            .await
            .expect("the seat prompt compiles again");
    let text = &after.prompt.text;
    assert!(
        text.contains("objective: Launch the customer portal"),
        "{text}"
    );
    assert!(text.contains("size_estimate: l"), "{text}");
    assert!(text.contains("complexity: moderate"), "{text}");
    assert!(text.contains("autonomy: approval"), "{text}");
    assert!(
        text.contains("outputs: Business case, Delivery plan"),
        "{text}"
    );
    assert!(text.contains("stage: proposed"), "{text}");

    // Approve, then promote to a programme: the programme carries the request's autonomy ceiling.
    let (status, approved) = running
        .invoke(
            "project_requests.approve",
            TOKEN,
            json!({"id": request_id.to_string()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{approved}");
    let approved_out = approved.get("output").unwrap_or(&approved);
    assert_eq!(approved_out["status"], "approved", "{approved}");
    assert_eq!(approved_out["stage"], "accepted", "{approved}");

    let (status, promoted) = running
        .invoke(
            "project_requests.promote",
            TOKEN,
            json!({
                "id": request_id.to_string(),
                "title": "Customer portal programme",
                "scope_kind": "programme"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{promoted}");
    let promoted_out = promoted.get("output").unwrap_or(&promoted);
    assert_eq!(promoted_out["scope_kind"], "programme", "{promoted}");
    let programme_id = promoted_out["scope_id"]
        .as_str()
        .expect("programme scope id")
        .to_owned();
    assert_eq!(promoted_out["request"]["status"], "promoted", "{promoted}");
    assert_eq!(
        promoted_out["request"]["scope_kind"], "programme",
        "{promoted}"
    );
    let programme_uuid = Uuid::parse_str(&programme_id).expect("programme uuid");
    let (name, ceiling): (String, Option<String>) = sqlx::query_as(
        "SELECT name, autonomy_ceiling FROM programme WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.tenant_id)
    .bind(programme_uuid)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("read the promoted programme");
    assert_eq!(name, "Customer portal programme");
    assert_eq!(
        ceiling.as_deref(),
        Some("approval"),
        "promote writes the request's autonomy ceiling"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_partial_submit_stays_clarifying_and_leaves_unset_fields_alone() {
    let fx = fixture().await;
    let request_id = insert_project_request(&fx.pg, fx.tenant_id).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;
    let surface_id = format!("intake:project_request:{request_id}");
    let conversation = pointed_conversation(&fx, fx.user_id, request_id, &surface_id).await;

    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "submit",
            "source_component_id": "submit",
            "context": {
                "objective": "A first draft idea",
                "size_estimate": [],
                "complexity": null,
                "autonomy": "approval",
                "outputs": [{"name": "Business case", "selected": false}],
                "stage": "proposed"
            }
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["result"], "decision", "{body}");
    let request = &body["project_request"];
    assert_eq!(request["objective"], "A first draft idea", "{body}");
    assert_eq!(
        request["stage"], "clarifying",
        "an incomplete intake is clarifying, never the client's proposed stage: {body}"
    );
    assert!(request["size_estimate"].is_null(), "{body}");
    assert!(request["complexity"].is_null(), "{body}");
    assert_eq!(request["autonomy"], "approval", "{body}");
    assert_eq!(
        request["outputs"],
        json!([]),
        "every deselected row leaves no output: {body}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_submit_keeps_the_stored_note_of_each_retained_output() {
    let fx = fixture().await;
    let request_id = insert_project_request(&fx.pg, fx.tenant_id).await;
    sqlx::query("UPDATE project_request SET outputs = $2 WHERE tenant_id = $1 AND id = $3")
        .bind(fx.tenant_id)
        .bind(json!([
            {"title": "Business case", "note": "one page"},
            {"title": "Delivery plan", "note": "phase two"},
            {"title": "Dropped", "note": "not selected"}
        ]))
        .bind(request_id)
        .execute(&fx.pg.super_pool)
        .await
        .expect("seed the stored outputs with notes");
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;
    let surface_id = format!("intake:project_request:{request_id}");
    let conversation = pointed_conversation(&fx, fx.user_id, request_id, &surface_id).await;

    // The surface rows carry titles only; the submit reselects two of the three outputs.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "submit",
            "source_component_id": "submit",
            "context": {
                "objective": "Launch the portal",
                "size_estimate": ["l"],
                "complexity": ["moderate"],
                "autonomy": ["approval"],
                "outputs": [
                    {"name": "Business case", "selected": true},
                    {"name": "Delivery plan", "selected": true},
                    {"name": "Dropped", "selected": false}
                ],
                "stage": "proposed"
            }
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["result"], "decision", "{body}");
    assert_eq!(
        body["project_request"]["outputs"],
        json!([
            {"title": "Business case", "note": "one page"},
            {"title": "Delivery plan", "note": "phase two"}
        ]),
        "a retained output keeps its stored note: {body}"
    );
    assert_eq!(body["project_request"]["stage"], "proposed", "{body}");
    let stored: Value =
        sqlx::query_scalar("SELECT outputs FROM project_request WHERE tenant_id = $1 AND id = $2")
            .bind(fx.tenant_id)
            .bind(request_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("read the stored outputs");
    assert_eq!(
        stored,
        json!([
            {"title": "Business case", "note": "one page"},
            {"title": "Delivery plan", "note": "phase two"}
        ])
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_submit_on_a_non_editable_request_is_refused_409_and_a_rejected_one_is_editable() {
    let fx = fixture().await;
    let request_id = insert_project_request(&fx.pg, fx.tenant_id).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;
    let surface_id = format!("intake:project_request:{request_id}");
    let conversation = pointed_conversation(&fx, fx.user_id, request_id, &surface_id).await;
    let context = json!({
        "objective": "Launch the portal",
        "size_estimate": ["l"],
        "complexity": ["moderate"],
        "autonomy": ["approval"],
        "outputs": [{"name": "Business case", "selected": true}],
        "stage": "clarifying"
    });

    for status in ["approved", "promoted", "expired"] {
        sqlx::query("UPDATE project_request SET status = $3 WHERE tenant_id = $1 AND id = $2")
            .bind(fx.tenant_id)
            .bind(request_id)
            .bind(status)
            .execute(&fx.pg.super_pool)
            .await
            .expect("set the request status");
        let (code, body) = post_action(
            &running,
            TOKEN,
            conversation,
            json!({
                "surface_id": surface_id,
                "name": "submit",
                "source_component_id": "submit",
                "context": context.clone()
            }),
        )
        .await;
        assert_eq!(code, 409, "{status}: {body}");
        assert_eq!(body["type"], "request_not_editable", "{status}: {body}");
        assert!(
            body["detail"].as_str().unwrap_or_default().contains(status),
            "the refusal names the status: {body}"
        );
    }
    assert_eq!(
        copilot::invocations(&fx.pg, fx.tenant_id, "project_requests.update").await,
        0,
        "a refused submit never invokes the update"
    );
    let (objective, version): (Option<String>, i64) = sqlx::query_as(
        "SELECT objective, version FROM project_request WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.tenant_id)
    .bind(request_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("read the unchanged request");
    assert!(objective.is_none(), "a refused submit writes nothing");
    assert_eq!(version, 1, "a refused submit does not bump the version");

    // A rejected request is still editable from the intake surface.
    sqlx::query("UPDATE project_request SET status = 'rejected' WHERE tenant_id = $1 AND id = $2")
        .bind(fx.tenant_id)
        .bind(request_id)
        .execute(&fx.pg.super_pool)
        .await
        .expect("reject the request");
    let (code, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "submit",
            "source_component_id": "submit",
            "context": context
        }),
    )
    .await;
    assert_eq!(code, 200, "{body}");
    assert_eq!(body["project_request"]["status"], "rejected", "{body}");
    assert_eq!(
        body["project_request"]["objective"], "Launch the portal",
        "{body}"
    );
    assert_eq!(
        copilot::invocations(&fx.pg, fx.tenant_id, "project_requests.update").await,
        1,
        "the rejected request's submit invoked one update"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_intake_context_is_refused_without_writing() {
    let fx = fixture().await;
    let request_id = insert_project_request(&fx.pg, fx.tenant_id).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;
    let surface_id = format!("intake:project_request:{request_id}");
    let conversation = pointed_conversation(&fx, fx.user_id, request_id, &surface_id).await;

    let cases = [
        ("objective is not a string", json!({"objective": 42})),
        (
            "size_estimate names two values",
            json!({"size_estimate": ["l", "xl"]}),
        ),
        (
            "size_estimate array carries a non-string",
            json!({"size_estimate": [1]}),
        ),
        (
            "autonomy is an object",
            json!({"autonomy": {"value": "off"}}),
        ),
        (
            "outputs is not an array",
            json!({"outputs": "Business case"}),
        ),
        (
            "an output row has no name",
            json!({"outputs": [{"selected": true}]}),
        ),
        (
            "an output row selected is not a boolean",
            json!({"outputs": [{"name": "Business case", "selected": "yes"}]}),
        ),
        (
            "outputs repeat a title case-insensitively",
            json!({"outputs": [
                {"name": "Business case", "selected": true},
                {"name": " business CASE ", "selected": true}
            ]}),
        ),
        ("stage is not a string", json!({"stage": 7})),
    ];
    for (label, context) in cases {
        let (status, body) = post_action(
            &running,
            TOKEN,
            conversation,
            json!({
                "surface_id": surface_id,
                "name": "submit",
                "source_component_id": "submit",
                "context": context
            }),
        )
        .await;
        assert_eq!(status, 422, "{label}: {body}");
        assert_eq!(body["type"], "invalid_context", "{label}: {body}");
    }

    assert_eq!(
        copilot::invocations(&fx.pg, fx.tenant_id, "project_requests.update").await,
        0,
        "a refused context invokes no update"
    );
    let (objective, version): (Option<String>, i64) = sqlx::query_as(
        "SELECT objective, version FROM project_request WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.tenant_id)
    .bind(request_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("read the unchanged request");
    assert!(objective.is_none(), "the row was not written");
    assert_eq!(version, 1, "the row version was not bumped");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_users_conversation_is_404_and_a_low_scope_caller_is_403() {
    let fx = fixture().await;
    let request_id = insert_project_request(&fx.pg, fx.tenant_id).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;
    let surface_id = format!("intake:project_request:{request_id}");
    let context = json!({
        "objective": "Launch the portal",
        "size_estimate": ["m"],
        "complexity": ["moderate"],
        "autonomy": ["approval"],
        "outputs": [{"name": "Business case", "selected": true}],
        "stage": "clarifying"
    });

    // Another user's conversation is the same 404 as a missing one.
    let alice_conversation = pointed_conversation(&fx, fx.user_id, request_id, &surface_id).await;
    let dave_id = copilot::member(&fx.pg, fx.tenant_id, "dave", "viewer").await;
    let (status, body) = post_action(
        &running,
        "dev:dave",
        alice_conversation,
        json!({
            "surface_id": surface_id,
            "name": "submit",
            "source_component_id": "submit",
            "context": context.clone()
        }),
    )
    .await;
    assert_eq!(status, 404, "another user's conversation: {body}");

    // Dave's own conversation: the route accepts it, and the update is invoked as dave, whose
    // viewer role does not hold requests:write — a 403 with no write.
    let dave_conversation = pointed_conversation(&fx, dave_id, request_id, &surface_id).await;
    let (status, body) = post_action(
        &running,
        "dev:dave",
        dave_conversation,
        json!({
            "surface_id": surface_id,
            "name": "submit",
            "source_component_id": "submit",
            "context": context
        }),
    )
    .await;
    assert_eq!(status, 403, "the low-scope caller's update: {body}");
    assert_eq!(body["type"], "action-forbidden", "{body}");
    assert_eq!(
        copilot::invocations(&fx.pg, fx.tenant_id, "project_requests.update").await,
        0,
        "the refused update was never executed"
    );
    let version: i64 =
        sqlx::query_scalar("SELECT version FROM project_request WHERE tenant_id = $1 AND id = $2")
            .bind(fx.tenant_id)
            .bind(request_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("read the request version");
    assert_eq!(version, 1, "a refused submit writes nothing");
}
