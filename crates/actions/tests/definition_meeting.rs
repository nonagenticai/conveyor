//! S5.2 — the definition-meeting orchestration (D92, SPEC_V2 §6.9).
//!
//! Covers the manager's definition flow end to end: a proposed `project_request` →
//! `project_requests.definition_start` (meeting scheduled, expert panel resolved, request brief
//! written, expert contribution cards created and handed off with bound runs) → stub executor
//! runs produce contributions → `project_requests.definition_synthesize` (definition assets,
//! WBS draft document, output list, `project_request.definition` approval, live meeting with an
//! agenda item resolving the approval, `definition` and `meeting` surfaces) → feedback revises
//! and re-raises → the user's position and `meetings.close_item` write the decision arithmetic
//! (`via='meeting'`) → `project_requests.approve` → `project_requests.promote`. Also asserts
//! that the whole flow creates zero `message` / `message_thread` rows (D93), and the refusals:
//! an incomplete request, a missing expert binding, a non-manager convener, and synthesize
//! before start.
//!
//! `cargo test -p conveyor-actions --test definition_meeting`.

use crate::support;

use std::sync::{Arc, Mutex};

use conveyor_actions::{
    Authority, InvokeOutcome, InvokeRequest, UsageContext, invoke, registry, validate_input,
};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::executor::ExecutorKind;
use conveyor_domain::inference::CallerKind;
use conveyor_store::begin_scoped;
use conveyor_store::organisation::{
    NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx, job_create_tx,
    job_release_publish_tx,
};
use conveyor_store::run::{NewRun, insert_run_tx};
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const APP_KEY: &str = "conveyor";

/// Serialises the one test that binds the process-global inference stub URL.
static STUB_ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn uuid_of(value: &Value, field: &str) -> Uuid {
    text(value, field).parse().expect("uuid")
}

fn error_fields(body: &Value) -> Vec<String> {
    body["errors"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|error| error["field"].as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
    manager_actor: Uuid,
    list_id: Uuid,
    board_id: Uuid,
    project_id: Uuid,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the full catalogue export");
    conveyor_actions::board::matrix::clear_cache();
    let running = support::Running::start(&pg).await;

    // The manager agent's own principal (actor_kind = "agent"); its app_user exists so the
    // definition approval can name it as the requester.
    let manager_actor: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, display_name, kind)
         VALUES ('agent:definition-manager', 'definition manager', 'agent')
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("the manager agent principal");

    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Definition board {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create the meeting board's project: {created}");
    let project_id: Uuid = text(output(&created), "id").parse().expect("project uuid");
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({ "id": project_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "read the project: {view}");
    let board_id: Uuid = text(&output(&view)["boards"][0], "id")
        .parse()
        .expect("board uuid");
    let (status, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({ "id": board_id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "read the board: {board}");
    let lane = output(&board)["lists"]
        .as_array()
        .expect("the board's lanes")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .expect("an active lane");
    let list_id: Uuid = text(&lane["list"], "id").parse().expect("lane uuid");

    Fixture {
        pg,
        seeded,
        manager_actor,
        running,
        list_id,
        board_id,
        project_id,
    }
}

async fn definition_agent(pg: &support::Pg, seeded: &support::Seeded) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the definition agent");
    let suffix = Uuid::now_v7().simple().to_string()[..8].to_owned();
    let (capability_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, $2, 'Definition experts', 'active') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(format!("definition_{suffix}"))
    .fetch_one(&mut *tx)
    .await
    .expect("capability");
    let (agent_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, allowed_actions,
              max_iterations, timeout_secs)
         VALUES ($1, $2, $3, 'tool_agent', 'active', 'router/definition', 'agent@1', '{}', 3, 60)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(capability_id)
    .bind(format!("definition_{suffix}"))
    .fetch_one(&mut *tx)
    .await
    .expect("capability agent");
    tx.commit().await.expect("commit the definition agent");
    (capability_id, agent_id)
}

/// One active `internal_agent` role binding: job `job_key = role`, a published release, and an
/// active binding carrying `meta.authority` (the run action allowlist) and, when supplied,
/// `meta.convener_meeting_types` (the meeting-type convener right).
async fn seed_role_binding(
    pg: &support::Pg,
    seeded: &support::Seeded,
    capability_id: Uuid,
    agent_id: Uuid,
    role: &str,
    authority: Value,
    convener_meeting_types: Option<Value>,
) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the role binding");
    // A role's `job_catalogue` row is unique per tenant; a second binding for the same role
    // (e.g. a newer unentitled manager binding) reuses the existing job and its release.
    let existing_job: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM job_catalogue WHERE tenant_id = $1 AND job_key = $2")
            .bind(seeded.tenant.as_uuid())
            .bind(role)
            .fetch_optional(&mut *tx)
            .await
            .expect("look up the role's existing job");
    let job_id = if let Some(job_id) = existing_job {
        job_id
    } else {
        let suffix = Uuid::now_v7().simple().to_string()[..8].to_owned();
        let industry = industry_create_tx(
            &mut tx,
            seeded.tenant,
            &NewIndustry {
                key: format!("ind-{role}-{suffix}"),
                name: "Definition industry".to_owned(),
                meta: json!({}),
            },
        )
        .await
        .expect("industry");
        let department_name = format!("definition-{role}-{suffix}");
        let department = conveyor_store::actions::department_create(
            &mut tx,
            seeded.tenant,
            &conveyor_store::actions::NewDepartment {
                name: department_name.as_str(),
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
            seeded.tenant,
            &NewJob {
                job_key: role.to_owned(),
                industry_id: industry.id,
                family: "delivery".to_owned(),
                title: format!("{role} role"),
                status: "active".to_owned(),
                definition: json!({
                    "executor_kind": "internal_agent",
                    "prompt_recipe": "agent@1",
                    "model_ref": "router/definition",
                    "title": format!("{role} definition role"),
                    "charter": "Contribute the expert view to the definition.",
                    "limits": {"cost_budget_usd": 100}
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
        job.id
    };
    let release = job_release_publish_tx(&mut tx, seeded.tenant, job_id)
        .await
        .expect("release");
    let mut binding_meta = json!({
        "limits": {"cost_budget_usd": 100},
        "authority": authority,
    });
    if let Some(types) = convener_meeting_types
        && let Some(map) = binding_meta.as_object_mut()
    {
        map.insert("convener_meeting_types".to_owned(), types);
    }
    let binding = job_binding_create_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::organisation::NewBinding {
            job_id,
            release_id: release.id,
            executor_kind: ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(agent_id),
            capability_id: Some(capability_id),
            meta: binding_meta,
            status: conveyor_domain::organisation::BindingStatus::Active,
        },
        &conveyor_domain::executor::Registry::builtin(),
    )
    .await
    .expect("binding");
    tx.commit().await.expect("commit the role binding");
    binding.id
}

async fn create_request(
    running: &support::Running,
    seeded: &support::Seeded,
    overrides: Value,
) -> String {
    let mut input = json!({
        "external_ref": format!("REQ-{}", Uuid::now_v7().simple()),
        "external_origin": "test",
        "payload": {"title": "Customer portal"},
        "objective": "Deliver the customer portal",
        "size_estimate": "m",
        "complexity": "moderate",
        "autonomy": "approval",
        "outputs": [{"title": "Business case", "note": "one page"}, "Delivery plan"],
        "stage": "proposed",
        "requested_by": seeded.user_id,
        "scope_kind": "project",
    });
    if let (Some(base), Some(extra)) = (input.as_object_mut(), overrides.as_object()) {
        for (key, value) in extra {
            base.insert(key.clone(), value.clone());
        }
    }
    let (status, body) = running
        .invoke("project_requests.create", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 201, "create the project request: {body}");
    text(output(&body), "id")
}

async fn invoke_as_manager(
    f: &Fixture,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, conveyor_actions::ActionError> {
    invoke(
        &f.pg.runtime,
        registry(),
        f.seeded.tenant,
        InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: f.manager_actor,
            actor_kind: "agent".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some(format!("rid-{action}")),
            trace_id: Some(format!("trace-{action}")),
            depth: 0,
            app_key: APP_KEY.to_owned(),
            usage: None::<UsageContext>,
        },
    )
    .await
}

/// Invoke a manager action attributed to a run bound to the manager's job binding, so the
/// job-authority gate (`meta.authority` action allowlist + tenant matrix) is exercised too.
async fn invoke_as_manager_in_run(
    f: &Fixture,
    action: &str,
    input: Value,
    run_id: Uuid,
) -> Result<InvokeOutcome, conveyor_actions::ActionError> {
    invoke(
        &f.pg.runtime,
        registry(),
        f.seeded.tenant,
        InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: f.manager_actor,
            actor_kind: "agent".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some(format!("rid-{action}")),
            trace_id: Some(format!("trace-{action}")),
            depth: 0,
            app_key: APP_KEY.to_owned(),
            usage: Some(UsageContext {
                caller_kind: CallerKind::ProcessStep,
                run_id: Some(run_id),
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
}

async fn call(
    running: &support::Running,
    action: &str,
    input: Value,
    if_match: Option<&str>,
) -> (u16, Value) {
    let (status, body) = running
        .invoke(action, TOKEN, input, if_match, None, None)
        .await;
    (status, output(&body).clone())
}

async fn message_counts(pg: &support::Pg, tenant_id: Uuid) -> (i64, i64) {
    let messages: i64 = sqlx::query_scalar("SELECT count(*) FROM message WHERE tenant_id = $1")
        .bind(tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count message rows");
    let threads: i64 =
        sqlx::query_scalar("SELECT count(*) FROM message_thread WHERE tenant_id = $1")
            .bind(tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count message_thread rows");
    (messages, threads)
}

async fn hydrate(
    pg: &support::Pg,
    tenant: TenantId,
    kind: &str,
    subject_kind: &str,
    subject_id: Uuid,
) -> Option<Value> {
    let surface_ref = conveyor_domain::copilot::SurfaceRef {
        surface_id: conveyor_store::surface::surface_id(kind, subject_kind, subject_id),
        kind: kind.to_owned(),
        subject_kind: subject_kind.to_owned(),
        subject_id,
    };
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the surface hydration");
    let document = conveyor_actions::surfaces::hydrate_surface_tx(&mut tx, tenant, &surface_ref)
        .await
        .expect("hydrate the surface");
    tx.commit().await.expect("commit the surface hydration");
    document
}

/// The exact deliverable rows of a hydrated `outputs` surface: `(title, meta, note)` per
/// deliverable in list order. `meta` is the emitted kind/status caption (`expected` when no kind).
fn outputs_deliverable_rows(document: &Value) -> Vec<(String, String, Option<String>)> {
    let components = document["createSurface"]["components"]
        .as_array()
        .expect("outputs surface components");
    let text = |id: &str| -> Option<String> {
        components
            .iter()
            .find(|component| component["id"].as_str() == Some(id))
            .and_then(|component| component["text"].as_str())
            .map(str::to_owned)
    };
    let list = components
        .iter()
        .find(|component| component["id"].as_str() == Some("deliverables"))
        .expect("outputs surface lists its deliverables");
    let children = list["children"].as_array().expect("deliverable child ids");
    children
        .iter()
        .enumerate()
        .map(|(index, child)| {
            let prefix = child.as_str().expect("deliverable component id");
            assert_eq!(prefix, format!("deliverable-{index}"));
            (
                text(&format!("{prefix}-title")).expect("deliverable title"),
                text(&format!("{prefix}-meta")).expect("deliverable status"),
                text(&format!("{prefix}-note")),
            )
        })
        .collect()
}

/// A stub inference router answering one short assistant message.
async fn stub_router() -> String {
    let models: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let state = models.clone();
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
            let state = state.clone();
            async move {
                if let Some(model) = body.get("model").and_then(Value::as_str) {
                    state.lock().expect("models").push(model.to_owned());
                }
                axum::Json(json!({
                    "id": "chatcmpl-definition",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": "the runtime draft"},
                        "finish_reason": "stop"
                    }],
                    "usage": {"total_tokens": 7}
                }))
            }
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn definition_meeting_flows_from_request_to_promoted_project() {
    let f = fixture().await;
    let (capability_id, agent_id) = definition_agent(&f.pg, &f.seeded).await;
    // A realistically wired manager binding: `meta.authority` is the action allowlist
    // (job_authority), while `meta.convener_meeting_types` carries the meeting convener right.
    let manager_binding = seed_role_binding(
        &f.pg,
        &f.seeded,
        capability_id,
        agent_id,
        "project_manager",
        json!([
            "project_requests.definition_start",
            "project_requests.definition_synthesize",
            "meetings.schedule",
            "meetings.open",
            "meetings.agenda_add",
            "meetings.invite",
            "cards.create",
            "cards.assign",
        ]),
        Some(json!("project_definition")),
    )
    .await;
    for role in [
        "business_analyst",
        "solution_architect",
        "benefits_manager",
        "risk_manager",
        "quality_manager",
        "architect",
        "product_owner",
    ] {
        seed_role_binding(
            &f.pg,
            &f.seeded,
            capability_id,
            agent_id,
            role,
            json!("*"),
            None,
        )
        .await;
    }
    let mut run_tx = begin_scoped(&f.pg.runtime, f.seeded.tenant)
        .await
        .expect("scope the manager run");
    let mut manager_run = NewRun::new(f.project_id, None);
    manager_run.job_binding_id = Some(manager_binding);
    let manager_run_id = insert_run_tx(&mut run_tx, f.seeded.tenant, &manager_run)
        .await
        .expect("the manager run")
        .id;
    run_tx.commit().await.expect("commit the manager run");

    let request_id = create_request(&f.running, &f.seeded, json!({})).await;
    let request_uuid: Uuid = request_id.parse().expect("request uuid");
    assert_eq!(
        message_counts(&f.pg, f.seeded.tenant_id).await,
        (0, 0),
        "the fixture starts with zero message/message_thread rows"
    );

    // ── start: meeting, brief, expert cards and bound runs ─────────────────────────────
    let started = invoke_as_manager_in_run(
        &f,
        "project_requests.definition_start",
        json!({"id": request_id, "list_id": f.list_id}),
        manager_run_id,
    )
    .await
    .expect("definition_start succeeds");
    assert_eq!(started.status, 201, "{}", started.body);
    let start = started.body["output"].clone();
    let meeting_id = text(&start, "meeting_id");
    let meeting_uuid: Uuid = meeting_id.parse().expect("meeting uuid");
    let meeting_card_id = uuid_of(&start, "meeting_card_id");
    let brief_artifact_id = uuid_of(&start, "brief_artifact_id");
    let brief_asset_id = uuid_of(&start, "brief_asset_id");
    assert_eq!(start["meeting_type_key"], "project_definition");
    assert_eq!(start["manager_binding_id"], manager_binding.to_string());
    let panel = start["panel"].as_array().expect("panel");
    let roles: Vec<&str> = panel
        .iter()
        .filter_map(|member| member["role"].as_str())
        .collect();
    assert_eq!(
        roles,
        ["business_analyst", "solution_architect", "risk_manager"],
        "the deterministic panel for size m / complexity moderate / these outputs"
    );

    let meeting_row: (String, String, Uuid) = sqlx::query_as(
        "SELECT m.status, t.key, m.card_id
           FROM meeting m
           JOIN meeting_type t ON t.id = m.meeting_type_id AND t.tenant_id = m.tenant_id
          WHERE m.tenant_id = $1 AND m.id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(meeting_uuid)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the meeting row");
    assert_eq!(meeting_row.0, "scheduled");
    assert_eq!(meeting_row.1, "project_definition");
    assert_eq!(meeting_row.2, meeting_card_id, "the meeting is a card");

    let brief_meta: Value = sqlx::query_scalar(
        "SELECT meta FROM architecture_artifact WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(brief_artifact_id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the brief artefact");
    assert_eq!(brief_meta["role"], "definition_brief");
    assert_eq!(brief_meta["project_request_id"], request_id.as_str());
    assert_eq!(brief_meta["meeting_id"], meeting_id.as_str());
    let brief_asset_meta: Value =
        sqlx::query_scalar("SELECT meta FROM governed_asset WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(brief_asset_id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("the brief governed asset");
    assert_eq!(brief_asset_meta["role"], "request_brief");
    assert_eq!(brief_asset_meta["project_request_id"], request_id.as_str());

    let attendance: Vec<(String, String, Uuid, String)> = sqlx::query_as(
        "SELECT participant_kind, seat, participant_id, response_state
           FROM meeting_attendance
          WHERE tenant_id = $1 AND meeting_id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(meeting_uuid)
    .fetch_all(&f.pg.super_pool)
    .await
    .expect("the meeting attendance");
    assert!(
        attendance
            .iter()
            .any(|(kind, seat, id, _)| kind == "job_binding"
                && seat == "chair"
                && *id == manager_binding),
        "the manager binding is the chair: {attendance:?}"
    );
    assert!(
        attendance
            .iter()
            .any(|(kind, seat, id, _)| kind == "app_user"
                && seat == "member"
                && *id == f.seeded.user_id),
        "the requesting user is invited: {attendance:?}"
    );

    let mut run_ids: Vec<Uuid> = Vec::with_capacity(panel.len());
    for member in panel {
        let binding_id = uuid_of(member, "job_binding_id");
        let card_id = uuid_of(member, "card_id");
        let run_id = uuid_of(member, "run_id");
        run_ids.push(run_id);
        assert!(
            attendance
                .iter()
                .any(|(kind, seat, id, _)| kind == "job_binding"
                    && seat == "member"
                    && *id == binding_id),
            "expert binding {binding_id} is invited as a member: {attendance:?}"
        );
        let run_row: (String, Option<Uuid>) = sqlx::query_as(
            "SELECT status, job_binding_id FROM run WHERE tenant_id = $1 AND id = $2",
        )
        .bind(f.seeded.tenant_id)
        .bind(run_id)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("the bound run");
        assert_eq!(run_row.0, "queued", "the bound run starts queued");
        assert_eq!(run_row.1, Some(binding_id));
        let card_row: (Option<Uuid>, Value, String, String) = sqlx::query_as(
            "SELECT c.job_binding_id, c.meta, ct.code, c.list_id::text
               FROM card c
               JOIN card_type ct ON ct.id = c.card_type_id AND ct.tenant_id = c.tenant_id
              WHERE c.tenant_id = $1 AND c.id = $2",
        )
        .bind(f.seeded.tenant_id)
        .bind(card_id)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("the expert card");
        assert_eq!(
            card_row.0,
            Some(binding_id),
            "the card is assigned to the expert binding"
        );
        assert_eq!(card_row.2, "meeting_action");
        assert_eq!(card_row.3, f.list_id.to_string());
        assert_eq!(card_row.1["definition_role"], member["role"]);
        assert_eq!(card_row.1["project_request_id"], request_id.as_str());
        let handoff = &card_row.1["handoff"];
        assert!(
            handoff["acceptance"]
                .as_array()
                .is_some_and(|items| !items.is_empty()),
            "the handoff names acceptance criteria: {handoff}"
        );
        assert_eq!(
            handoff["artifact_ids"][0],
            brief_artifact_id.to_string(),
            "the handoff names the brief artefact"
        );
        let memories: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM work_package_memory
              WHERE tenant_id = $1 AND card_id = $2 AND run_id = $3 AND kind = 'fact'",
        )
        .bind(f.seeded.tenant_id)
        .bind(card_id)
        .bind(run_id)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("count handoff memory rows");
        assert_eq!(memories, 1, "the handoff wrote one hot memory row");
    }

    // ── stub executor contributes ───────────────────────────────────────────────────────
    let _guard = STUB_ENV.lock().await;
    let router = stub_router().await;
    support::register_service_endpoint(&f.pg, f.seeded.tenant, "llm_medium", &router, None).await;
    for run_id in &run_ids {
        conveyor_actions::executor::execute_run(&f.pg.runtime, f.seeded.tenant, APP_KEY, *run_id)
            .await
            .expect("run.execute");
        let (status, class, message): (String, Option<String>, Option<String>) = sqlx::query_as(
            "SELECT status, error_class, error_message FROM run
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(f.seeded.tenant_id)
        .bind(*run_id)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("read the executed run");
        assert_eq!(
            status, "succeeded",
            "run {run_id} succeeds under the stub: {class:?} {message:?}"
        );
        let documents: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM document
              WHERE tenant_id = $1 AND meta->>'run_id' = $2",
        )
        .bind(f.seeded.tenant_id)
        .bind(run_id.to_string())
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("count the contribution documents");
        assert_eq!(documents, 1, "run {run_id} wrote one draft document");
    }

    // ── synthesize: definition assets, WBS draft, approval, open meeting, agenda ────────
    let synthesized = invoke_as_manager_in_run(
        &f,
        "project_requests.definition_synthesize",
        json!({"id": request_id}),
        manager_run_id,
    )
    .await
    .expect("definition_synthesize succeeds");
    assert_eq!(synthesized.status, 201, "{}", synthesized.body);
    let synth = synthesized.body["output"].clone();
    let first_approval = uuid_of(&synth, "approval_id");
    let agenda_item_id = text(&synth, "agenda_item_id");
    let wbs_document_id = uuid_of(&synth, "wbs_document_id");
    assert_eq!(synth["revised"], false);
    let kinds: Vec<&str> = synth["assets"]
        .as_array()
        .expect("assets")
        .iter()
        .filter_map(|asset| asset["kind"].as_str())
        .collect();
    assert_eq!(
        kinds,
        ["charter", "blueprint", "risk_strategy"],
        "the default definition assets for a project panel with the architect and risk expert"
    );
    let contributions = synth["contributions"].as_array().expect("contributions");
    assert_eq!(contributions.len(), 3);
    assert!(
        contributions
            .iter()
            .all(|row| row["contributed"] == true && row["run_status"] == "succeeded"),
        "every expert contribution was collected: {contributions:?}"
    );
    assert_eq!(synth["outputs"], json!(["Business case", "Delivery plan"]));
    assert_eq!(synth["definition_surface"]["kind"], "definition");
    assert_eq!(
        synth["definition_surface"]["subject_kind"],
        "project_request"
    );
    assert_eq!(
        synth["definition_surface"]["subject_id"],
        request_id.as_str()
    );
    assert_eq!(synth["meeting_surface"]["kind"], "meeting");
    assert_eq!(synth["meeting_surface"]["subject_kind"], "meeting");
    assert_eq!(synth["meeting_surface"]["subject_id"], meeting_id.as_str());

    let (approval_kind, approval_status_db, approval_meta): (String, String, Value) =
        sqlx::query_as("SELECT kind, status, meta FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(first_approval)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("the definition approval");
    assert_eq!(approval_kind, "project_request.definition");
    assert_eq!(approval_status_db, "pending");
    assert_eq!(approval_meta["project_request_id"], request_id.as_str());
    assert_eq!(approval_meta["meeting_id"], meeting_id.as_str());
    assert!(
        approval_meta["evidence"]
            .as_array()
            .is_some_and(|items| items.len() >= 4),
        "the approval carries the definition as evidence: {approval_meta}"
    );
    assert_eq!(
        approval_meta["feedback"],
        Value::Null,
        "a first synthesis carries no revision feedback"
    );
    let meeting_status: String =
        sqlx::query_scalar("SELECT status FROM meeting WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(meeting_uuid)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("the meeting status");
    assert_eq!(meeting_status, "live", "synthesize opens the meeting");
    let agenda: Vec<(Uuid, String, Uuid, Option<String>)> = sqlx::query_as(
        "SELECT id, resolved_kind, resolved_id, outcome
           FROM meeting_agenda_item
          WHERE tenant_id = $1 AND meeting_id = $2
          ORDER BY sequence",
    )
    .bind(f.seeded.tenant_id)
    .bind(meeting_uuid)
    .fetch_all(&f.pg.super_pool)
    .await
    .expect("the meeting agenda");
    assert_eq!(agenda.len(), 1);
    assert_eq!(agenda[0].1, "approval");
    assert_eq!(agenda[0].2, first_approval);
    assert!(agenda[0].3.is_none());
    assert_eq!(agenda[0].0.to_string(), agenda_item_id);
    let asset_links: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM governed_asset
          WHERE tenant_id = $1
            AND meta->>'role' = 'definition_asset'
            AND meta->>'project_request_id' = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(request_id.as_str())
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count definition assets");
    assert_eq!(asset_links, 3);
    let wbs_category: Option<String> =
        sqlx::query_scalar("SELECT category FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(wbs_document_id)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("the WBS draft document");
    assert_eq!(wbs_category.as_deref(), Some("project-wbs"));

    // A pending approval refuses a non-feedback re-synthesis.
    let pending_err = invoke_as_manager_in_run(
        &f,
        "project_requests.definition_synthesize",
        json!({"id": request_id}),
        manager_run_id,
    )
    .await
    .expect_err("a second synthesis without feedback is refused");
    assert_eq!(pending_err.status, 409, "{pending_err:?}");
    assert_eq!(pending_err.code, "definition_approval_pending");

    // Surfaces hydrate from the live rows: definition carries the approval id, meeting the agenda.
    let definition_document = hydrate(
        &f.pg,
        f.seeded.tenant,
        "definition",
        "project_request",
        request_uuid,
    )
    .await
    .expect("the definition surface hydrates");
    let definition_text = definition_document.to_string();
    assert!(
        definition_text.contains(first_approval.to_string().as_str()),
        "the definition surface carries the pending approval id"
    );
    assert!(definition_text.contains("Project charter"));
    let meeting_document = hydrate(&f.pg, f.seeded.tenant, "meeting", "meeting", meeting_uuid)
        .await
        .expect("the meeting surface hydrates");
    let meeting_text = meeting_document.to_string();
    assert!(
        meeting_text.contains("Approve the Project definition"),
        "the meeting surface shows the deciding agenda item: {meeting_text}"
    );

    // `surfaces.show` and `definition_synthesize` share the one validated pointer builder
    // (`store::surface::surface_ref`). Assert the exact canonical pointer object — not just
    // mutual equality — so a hand-built or drifted pointer (wrong key, id or subject) fails.
    let canonical_definition =
        conveyor_store::surface::surface_ref("definition", "project_request", request_uuid)
            .expect("the canonical definition surface pointer validates");
    assert_eq!(
        canonical_definition.surface_id,
        format!("definition:project_request:{request_id}")
    );
    assert_eq!(canonical_definition.kind, "definition");
    assert_eq!(canonical_definition.subject_kind, "project_request");
    assert_eq!(canonical_definition.subject_id, request_uuid);
    let expected_definition_pointer = json!({
        "surface_id": canonical_definition.surface_id,
        "kind": canonical_definition.kind,
        "subject_kind": canonical_definition.subject_kind,
        "subject_id": canonical_definition.subject_id,
    });
    assert_eq!(
        expected_definition_pointer
            .as_object()
            .expect("the expected pointer is an object")
            .len(),
        4
    );
    assert_eq!(
        synth["definition_surface"], expected_definition_pointer,
        "definition_synthesize returns the exact canonical definition pointer"
    );
    let (status, shown) = call(
        &f.running,
        "surfaces.show",
        json!({"kind": "definition", "subject_kind": "project_request", "subject_id": request_id}),
        None,
    )
    .await;
    assert_eq!(status, 200, "{shown}");
    assert_eq!(
        shown, expected_definition_pointer,
        "surfaces.show returns the exact canonical definition pointer"
    );
    let canonical_meeting =
        conveyor_store::surface::surface_ref("meeting", "meeting", meeting_uuid)
            .expect("the canonical meeting surface pointer validates");
    assert_eq!(
        canonical_meeting.surface_id,
        format!("meeting:meeting:{meeting_id}")
    );
    assert_eq!(canonical_meeting.kind, "meeting");
    assert_eq!(canonical_meeting.subject_kind, "meeting");
    assert_eq!(canonical_meeting.subject_id, meeting_uuid);
    let expected_meeting_pointer = json!({
        "surface_id": canonical_meeting.surface_id,
        "kind": canonical_meeting.kind,
        "subject_kind": canonical_meeting.subject_kind,
        "subject_id": canonical_meeting.subject_id,
    });
    assert_eq!(
        synth["meeting_surface"], expected_meeting_pointer,
        "definition_synthesize returns the exact canonical meeting pointer"
    );
    let (status, shown_meeting) = call(
        &f.running,
        "surfaces.show",
        json!({"kind": "meeting", "subject_kind": "meeting", "subject_id": meeting_id}),
        None,
    )
    .await;
    assert_eq!(status, 200, "{shown_meeting}");
    assert_eq!(
        shown_meeting, expected_meeting_pointer,
        "surfaces.show returns the exact canonical meeting pointer"
    );
    let mut pointer_keys: Vec<&str> = synth["definition_surface"]
        .as_object()
        .expect("the definition surface pointer is an object")
        .keys()
        .map(String::as_str)
        .collect();
    pointer_keys.sort_unstable();
    assert_eq!(
        pointer_keys,
        ["kind", "subject_id", "subject_kind", "surface_id"],
        "the pointer keys are unchanged"
    );

    // ── feedback revises and re-raises ──────────────────────────────────────────────────
    let revised = invoke_as_manager_in_run(
        &f,
        "project_requests.definition_synthesize",
        json!({"id": request_id, "feedback": "Tighten the scope to phase one"}),
        manager_run_id,
    )
    .await
    .expect("a feedback synthesis succeeds");
    assert_eq!(revised.status, 201, "{}", revised.body);
    let revised_out = revised.body["output"].clone();
    let second_approval = uuid_of(&revised_out, "approval_id");
    let revised_item_id = text(&revised_out, "agenda_item_id");
    assert_ne!(second_approval, first_approval);
    assert_eq!(revised_out["revised"], true);
    let first_status: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(first_approval)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("the voided approval");
    assert_eq!(first_status, "voided");
    let void_events: Vec<(String, String, Value)> = sqlx::query_as(
        "SELECT topic, type, payload FROM event
          WHERE tenant_id = $1 AND topic = $2 AND type = 'approval.voided'
          ORDER BY seq",
    )
    .bind(f.seeded.tenant_id)
    .bind(format!("approval:{first_approval}"))
    .fetch_all(&f.pg.super_pool)
    .await
    .expect("the approval.voided outbox event");
    assert_eq!(
        void_events.len(),
        1,
        "one void event for the superseded approval"
    );
    assert_eq!(void_events[0].2["approval_id"], first_approval.to_string());
    let agenda: Vec<(Uuid, String, Uuid, Option<String>)> = sqlx::query_as(
        "SELECT id, resolved_kind, resolved_id, outcome
           FROM meeting_agenda_item
          WHERE tenant_id = $1 AND meeting_id = $2
          ORDER BY sequence",
    )
    .bind(f.seeded.tenant_id)
    .bind(meeting_uuid)
    .fetch_all(&f.pg.super_pool)
    .await
    .expect("the revised agenda");
    assert_eq!(agenda.len(), 2);
    assert_eq!(agenda[0].2, first_approval);
    assert_eq!(agenda[0].3.as_deref(), Some("deferred"));
    assert_eq!(agenda[1].2, second_approval);
    assert!(agenda[1].3.is_none());
    assert_eq!(agenda[1].0.to_string(), revised_item_id);
    let feedback_comments: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM comment
          WHERE tenant_id = $1 AND card_id = $2 AND body LIKE '%Tighten the scope to phase one%'",
    )
    .bind(f.seeded.tenant_id)
    .bind(meeting_card_id)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count the meeting-card feedback comments");
    assert_eq!(feedback_comments, 1);
    let definition_document = hydrate(
        &f.pg,
        f.seeded.tenant,
        "definition",
        "project_request",
        request_uuid,
    )
    .await
    .expect("the revised definition surface hydrates");
    let definition_text = definition_document.to_string();
    assert!(definition_text.contains(second_approval.to_string().as_str()));
    assert!(!definition_text.contains(first_approval.to_string().as_str()));

    // ── decision: user position → close_item writes the approval via='meeting' ──────────
    let (status, responded) = call(
        &f.running,
        "meetings.respond",
        json!({
            "meeting_id": meeting_id,
            "participant_kind": "app_user",
            "participant_id": f.seeded.user_id,
            "response": "accepted",
        }),
        None,
    )
    .await;
    assert_eq!(status, 200, "{responded}");
    let (status, position) = call(
        &f.running,
        "meetings.position",
        json!({
            "meeting_id": meeting_id,
            "agenda_item_id": revised_item_id,
            "participant_kind": "app_user",
            "participant_id": f.seeded.user_id,
            "stance": "approve",
            "rationale": "The definition is complete",
            "surface": "web",
        }),
        None,
    )
    .await;
    assert_eq!(status, 201, "{position}");
    let (status, closed) = call(
        &f.running,
        "meetings.close_item",
        json!({"meeting_id": meeting_id, "agenda_item_id": revised_item_id}),
        None,
    )
    .await;
    assert_eq!(status, 200, "{closed}");
    assert_eq!(closed["approval_status"], "approved");
    assert_eq!(closed["decisions_written"], 1);
    assert_eq!(closed["counted_positions"], 1);
    let decision: (String, Value) = sqlx::query_as(
        "SELECT decision, via FROM approval_decision WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(second_approval)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("the meeting decision row");
    assert_eq!(decision.0, "approve");
    assert_eq!(decision.1["surface"], "meeting");
    assert_eq!(decision.1["meeting_id"], meeting_id.as_str());
    let second_status: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(second_approval)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("the approved definition approval");
    assert_eq!(second_status, "approved");

    // ── approve → promote ───────────────────────────────────────────────────────────────
    let (status, approved) = call(
        &f.running,
        "project_requests.approve",
        json!({"id": request_id}),
        None,
    )
    .await;
    assert_eq!(status, 200, "{approved}");
    assert_eq!(approved["status"], "approved");
    assert_eq!(approved["stage"], "accepted");
    let (status, promoted) = call(
        &f.running,
        "project_requests.promote",
        json!({"id": request_id}),
        None,
    )
    .await;
    assert_eq!(status, 200, "{promoted}");
    assert_eq!(promoted["scope_kind"], "project");
    let project_id = text(&promoted, "project_id");
    let project_uuid: Uuid = project_id.parse().expect("project uuid");
    let ceiling: Option<String> =
        sqlx::query_scalar("SELECT autonomy_ceiling FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(project_uuid)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("the promoted project");
    assert_eq!(ceiling.as_deref(), Some("approval"));
    let deliverables: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM project_deliverable
          WHERE tenant_id = $1 AND project_id = $2
          ORDER BY name",
    )
    .bind(f.seeded.tenant_id)
    .bind(project_uuid)
    .fetch_all(&f.pg.super_pool)
    .await
    .expect("the promoted deliverables");
    assert_eq!(
        deliverables.iter().map(String::as_str).collect::<Vec<_>>(),
        ["Business case", "Delivery plan"]
    );

    // The post-promote project-subject definition surface lists the definition assets the
    // request owns, and the request subject still lists them too.
    let project_definition = hydrate(
        &f.pg,
        f.seeded.tenant,
        "definition",
        "project",
        project_uuid,
    )
    .await
    .expect("the promoted project's definition surface hydrates");
    let project_definition_text = project_definition.to_string();
    for title in ["Project charter", "Blueprint", "Risk strategy"] {
        assert!(
            project_definition_text.contains(title),
            "the project definition surface lists {title:?}: {project_definition_text}"
        );
    }
    let request_definition = hydrate(
        &f.pg,
        f.seeded.tenant,
        "definition",
        "project_request",
        request_uuid,
    )
    .await
    .expect("the request definition surface still hydrates after promotion");
    assert!(
        request_definition.to_string().contains("Project charter"),
        "the request-subject definition surface keeps its assets"
    );

    // D93: no cross-seat message path was written anywhere in the flow.
    assert_eq!(
        message_counts(&f.pg, f.seeded.tenant_id).await,
        (0, 0),
        "the definition flow creates zero message and message_thread rows"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn definition_start_refuses_incomplete_requests_missing_bindings_and_non_managers() {
    let f = fixture().await;
    let (capability_id, agent_id) = definition_agent(&f.pg, &f.seeded).await;
    seed_role_binding(
        &f.pg,
        &f.seeded,
        capability_id,
        agent_id,
        "project_manager",
        json!([
            "project_requests.definition_start",
            "project_requests.definition_synthesize",
        ]),
        Some(json!("project_definition")),
    )
    .await;

    // An unset/incomplete request is refused 422 naming every missing field.
    let incomplete_id = create_request(
        &f.running,
        &f.seeded,
        json!({
            "objective": null,
            "outputs": null,
            "size_estimate": null,
            "complexity": null,
            "autonomy": null,
            "stage": "opened",
        }),
    )
    .await;
    let (status, body) = call(
        &f.running,
        "project_requests.definition_start",
        json!({"id": incomplete_id, "list_id": f.list_id}),
        None,
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    let fields = error_fields(&body);
    for expected in [
        "objective",
        "outputs",
        "size_estimate",
        "complexity",
        "autonomy",
        "stage",
    ] {
        assert!(
            fields.iter().any(|field| field.as_str() == expected),
            "the refusal names {expected:?}: {fields:?}"
        );
    }

    // A complete request with no expert bindings is refused naming the role.
    let complete_id = create_request(&f.running, &f.seeded, json!({})).await;
    let (status, body) = call(
        &f.running,
        "project_requests.definition_start",
        json!({"id": complete_id, "list_id": f.list_id}),
        None,
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "expert_binding_missing", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("business_analyst")),
        "the refusal names the missing expert role: {body}"
    );

    // A non-manager binding named as the convener is refused.
    let non_manager = seed_role_binding(
        &f.pg,
        &f.seeded,
        capability_id,
        agent_id,
        "business_analyst",
        json!(["project_requests.definition_start"]),
        Some(json!("project_definition")),
    )
    .await;
    let (status, body) = call(
        &f.running,
        "project_requests.definition_start",
        json!({
            "id": complete_id,
            "list_id": f.list_id,
            "manager_binding_id": non_manager,
        }),
        None,
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "not_manager_convener", "{body}");

    // An action-list `meta.authority` does not double as a convener right: without
    // `meta.convener_meeting_types` the manager binding is refused as convener.
    let manager_without_convener = seed_role_binding(
        &f.pg,
        &f.seeded,
        capability_id,
        agent_id,
        "project_manager",
        json!([
            "project_requests.definition_start",
            "project_requests.definition_synthesize",
        ]),
        None,
    )
    .await;
    let (status, body) = call(
        &f.running,
        "project_requests.definition_start",
        json!({
            "id": complete_id,
            "list_id": f.list_id,
            "manager_binding_id": manager_without_convener,
        }),
        None,
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "not_manager_convener", "{body}");

    // A complete draft at stage `clarifying` is refused with an accurate message naming the
    // stage the definition needs (`proposed`), not a bare "requires stage".
    let clarifying_id = create_request(&f.running, &f.seeded, json!({"stage": "clarifying"})).await;
    let (status, body) = call(
        &f.running,
        "project_requests.definition_start",
        json!({"id": clarifying_id, "list_id": f.list_id}),
        None,
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    assert_eq!(errors.len(), 1, "only the stage is unmet: {body}");
    assert_eq!(errors[0]["field"], "stage", "{body}");
    assert_eq!(errors[0]["code"], "invalid_value", "{body}");
    let detail = errors[0]["detail"].as_str().expect("stage detail");
    assert!(
        detail.contains("proposed"),
        "the refusal names the stage the definition needs: {detail}"
    );
    assert!(
        detail.contains("clarifying"),
        "the refusal names the current stage: {detail}"
    );

    // Synthesize before start is refused; nothing was written by the refusals.
    let (status, body) = call(
        &f.running,
        "project_requests.definition_synthesize",
        json!({"id": complete_id}),
        None,
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "definition_not_started", "{body}");
    let meetings: i64 = sqlx::query_scalar("SELECT count(*) FROM meeting WHERE tenant_id = $1")
        .bind(f.seeded.tenant_id)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("count meetings");
    assert_eq!(meetings, 0, "the refused starts wrote no meeting");
}

/// The manager binding (action-list authority + convener right) and the three expert bindings
/// the default m/moderate panel of `create_request` resolves.
async fn seed_definition_panel(f: &Fixture, capability_id: Uuid, agent_id: Uuid) -> Uuid {
    let manager = seed_role_binding(
        &f.pg,
        &f.seeded,
        capability_id,
        agent_id,
        "project_manager",
        json!([
            "project_requests.definition_start",
            "project_requests.definition_synthesize",
        ]),
        Some(json!("project_definition")),
    )
    .await;
    for role in ["business_analyst", "solution_architect", "risk_manager"] {
        seed_role_binding(
            &f.pg,
            &f.seeded,
            capability_id,
            agent_id,
            role,
            json!("*"),
            None,
        )
        .await;
    }
    manager
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn definition_start_is_single_panel_and_synth_scopes_contributions() {
    let f = fixture().await;
    let (capability_id, agent_id) = definition_agent(&f.pg, &f.seeded).await;
    seed_definition_panel(&f, capability_id, agent_id).await;
    let request_id = create_request(&f.running, &f.seeded, json!({})).await;

    let started = invoke_as_manager(
        &f,
        "project_requests.definition_start",
        json!({"id": request_id, "list_id": f.list_id}),
    )
    .await
    .expect("definition_start succeeds");
    assert_eq!(started.status, 201, "{}", started.body);
    let start = started.body["output"].clone();
    let brief_artifact_id = text(&start, "brief_artifact_id");

    let duplicate = invoke_as_manager(
        &f,
        "project_requests.definition_start",
        json!({"id": request_id, "list_id": f.list_id}),
    )
    .await
    .expect_err("a second definition_start is refused");
    assert_eq!(duplicate.status, 409, "{duplicate:?}");
    assert_eq!(duplicate.code, "definition_already_started");

    // Changing scope_kind on the draft changes the brief kind; the marker still refuses a
    // second panel/meeting.
    let (status, current) = call(
        &f.running,
        "project_requests.get",
        json!({"id": request_id}),
        None,
    )
    .await;
    assert_eq!(status, 200, "{current}");
    let version = current["version"].as_i64().expect("request version");
    let etag = format!("\"{version}\"");
    let (status, updated) = call(
        &f.running,
        "project_requests.update",
        json!({"id": request_id, "scope_kind": "programme"}),
        Some(etag.as_str()),
    )
    .await;
    assert_eq!(status, 200, "{updated}");
    let after_scope = invoke_as_manager(
        &f,
        "project_requests.definition_start",
        json!({"id": request_id, "list_id": f.list_id}),
    )
    .await
    .expect_err("a second start after a scope change is refused");
    assert_eq!(after_scope.status, 409, "{after_scope:?}");
    assert_eq!(after_scope.code, "definition_already_started");

    let meetings: i64 = sqlx::query_scalar("SELECT count(*) FROM meeting WHERE tenant_id = $1")
        .bind(f.seeded.tenant_id)
        .fetch_one(&f.pg.super_pool)
        .await
        .expect("count meetings");
    assert_eq!(meetings, 1, "only the first meeting exists");
    let briefs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM architecture_artifact
          WHERE tenant_id = $1
            AND meta->>'role' = 'definition_brief'
            AND meta->>'project_request_id' = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(request_id.as_str())
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count definition briefs");
    assert_eq!(briefs, 1, "only one brief artefact was written");
    let expert_cards: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM card
          WHERE tenant_id = $1
            AND meta->>'project_request_id' = $2
            AND meta->>'definition_role' IS NOT NULL",
    )
    .bind(f.seeded.tenant_id)
    .bind(request_id.as_str())
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count expert cards");
    assert_eq!(expert_cards, 3, "only one expert panel was created");

    // A stray card tied to the request but another definition meeting must not contribute.
    let stray_meeting = Uuid::now_v7();
    let (status, stray) = call(
        &f.running,
        "cards.create",
        json!({
            "board_id": f.board_id,
            "list_id": f.list_id,
            "name": "Stray panel contribution",
            "card_type_code": "meeting_action",
            "meta": {
                "definition_role": "business_analyst",
                "project_request_id": request_id.as_str(),
                "definition_meeting_id": stray_meeting.to_string(),
                "brief_artifact_id": brief_artifact_id,
            },
        }),
        None,
    )
    .await;
    assert_eq!(status, 201, "{stray}");

    let synthesized = invoke_as_manager(
        &f,
        "project_requests.definition_synthesize",
        json!({"id": request_id}),
    )
    .await
    .expect("definition_synthesize succeeds");
    assert_eq!(synthesized.status, 201, "{}", synthesized.body);
    let contributions = synthesized.body["output"]["contributions"]
        .as_array()
        .expect("contributions");
    assert_eq!(
        contributions.len(),
        3,
        "only the definition meeting's panel contributes: {contributions:?}"
    );
    assert!(
        contributions
            .iter()
            .all(|row| row["card_id"] != stray["id"]),
        "the stray card from another meeting is excluded: {contributions:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn definition_approval_gates_approve_promote_and_decided_synthesis() {
    let f = fixture().await;
    let (capability_id, agent_id) = definition_agent(&f.pg, &f.seeded).await;
    seed_definition_panel(&f, capability_id, agent_id).await;
    let request_id = create_request(&f.running, &f.seeded, json!({})).await;

    let started = invoke_as_manager(
        &f,
        "project_requests.definition_start",
        json!({"id": request_id, "list_id": f.list_id}),
    )
    .await
    .expect("definition_start succeeds");
    assert_eq!(started.status, 201, "{}", started.body);
    let synthesized = invoke_as_manager(
        &f,
        "project_requests.definition_synthesize",
        json!({"id": request_id}),
    )
    .await
    .expect("definition_synthesize succeeds");
    assert_eq!(synthesized.status, 201, "{}", synthesized.body);
    let first_approval = uuid_of(&synthesized.body["output"], "approval_id");

    // A started definition whose approval is pending gates approve and promote.
    let (status, body) = call(
        &f.running,
        "project_requests.approve",
        json!({"id": request_id}),
        None,
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "definition_pending", "{body}");
    sqlx::query(
        "UPDATE project_request SET status = 'approved', stage = 'accepted'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(request_id.parse::<Uuid>().expect("request uuid"))
    .execute(&f.pg.super_pool)
    .await
    .expect("stamp the request approved for the promote-gate probe");
    let (status, body) = call(
        &f.running,
        "project_requests.promote",
        json!({"id": request_id}),
        None,
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "definition_pending", "{body}");
    sqlx::query(
        "UPDATE project_request SET status = 'draft', stage = 'proposed'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(request_id.parse::<Uuid>().expect("request uuid"))
    .execute(&f.pg.super_pool)
    .await
    .expect("restore the draft request");

    // A rejected definition gates for definition_not_approved.
    sqlx::query("UPDATE approval SET status = 'rejected' WHERE tenant_id = $1 AND id = $2")
        .bind(f.seeded.tenant_id)
        .bind(first_approval)
        .execute(&f.pg.super_pool)
        .await
        .expect("reject the definition approval");
    let (status, body) = call(
        &f.running,
        "project_requests.approve",
        json!({"id": request_id}),
        None,
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "definition_not_approved", "{body}");
    sqlx::query(
        "UPDATE project_request SET status = 'approved', stage = 'accepted'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(request_id.parse::<Uuid>().expect("request uuid"))
    .execute(&f.pg.super_pool)
    .await
    .expect("stamp the request approved for the rejected-definition probe");
    let (status, body) = call(
        &f.running,
        "project_requests.promote",
        json!({"id": request_id}),
        None,
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "definition_not_approved", "{body}");
    sqlx::query(
        "UPDATE project_request SET status = 'draft', stage = 'proposed'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(request_id.parse::<Uuid>().expect("request uuid"))
    .execute(&f.pg.super_pool)
    .await
    .expect("restore the draft request");

    // A decided definition cannot be re-synthesized without feedback.
    let decided = invoke_as_manager(
        &f,
        "project_requests.definition_synthesize",
        json!({"id": request_id}),
    )
    .await
    .expect_err("a decided definition is refused without feedback");
    assert_eq!(decided.status, 409, "{decided:?}");
    assert_eq!(decided.code, "definition_already_decided");

    // Feedback after a rejection revises and re-raises; an explicit asset list drops the other
    // drafted kinds, and the dropped governed assets are archived.
    let revised = invoke_as_manager(
        &f,
        "project_requests.definition_synthesize",
        json!({
            "id": request_id,
            "feedback": "Address the rejection",
            "assets": [{"kind": "charter", "title": "Revised charter", "body": "Rejected draft revised."}],
        }),
    )
    .await
    .expect("feedback after rejection revises and re-raises");
    assert_eq!(revised.status, 201, "{}", revised.body);
    let revised_out = revised.body["output"].clone();
    let second_approval = uuid_of(&revised_out, "approval_id");
    assert_ne!(second_approval, first_approval);
    assert_eq!(revised_out["revised"], true);
    let active_assets: Vec<String> = sqlx::query_scalar(
        "SELECT kind FROM governed_asset
          WHERE tenant_id = $1
            AND meta->>'role' = 'definition_asset'
            AND meta->>'project_request_id' = $2
            AND status <> 'archived'
          ORDER BY kind",
    )
    .bind(f.seeded.tenant_id)
    .bind(request_id.as_str())
    .fetch_all(&f.pg.super_pool)
    .await
    .expect("active definition assets");
    assert_eq!(
        active_assets.iter().map(String::as_str).collect::<Vec<_>>(),
        ["charter"],
        "only the explicit revised asset remains active"
    );
    let archived_assets: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM governed_asset
          WHERE tenant_id = $1
            AND meta->>'role' = 'definition_asset'
            AND meta->>'project_request_id' = $2
            AND status = 'archived'",
    )
    .bind(f.seeded.tenant_id)
    .bind(request_id.as_str())
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("archived definition assets");
    assert_eq!(
        archived_assets, 2,
        "the dropped blueprint and risk assets are archived"
    );

    // The re-raised approval is pending again, so approve still gates.
    let (status, body) = call(
        &f.running,
        "project_requests.approve",
        json!({"id": request_id}),
        None,
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "definition_pending", "{body}");

    // An approved definition is final: no re-synthesis (with or without feedback), and the
    // request now approves and promotes.
    sqlx::query("UPDATE approval SET status = 'approved' WHERE tenant_id = $1 AND id = $2")
        .bind(f.seeded.tenant_id)
        .bind(second_approval)
        .execute(&f.pg.super_pool)
        .await
        .expect("approve the latest definition approval");
    let approved_decided = invoke_as_manager(
        &f,
        "project_requests.definition_synthesize",
        json!({"id": request_id}),
    )
    .await
    .expect_err("an approved definition is refused without feedback");
    assert_eq!(approved_decided.status, 409, "{approved_decided:?}");
    assert_eq!(approved_decided.code, "definition_already_decided");
    let approved_feedback = invoke_as_manager(
        &f,
        "project_requests.definition_synthesize",
        json!({"id": request_id, "feedback": "One more change"}),
    )
    .await
    .expect_err("an approved definition cannot be revised");
    assert_eq!(approved_feedback.status, 409, "{approved_feedback:?}");
    assert_eq!(approved_feedback.code, "definition_already_approved");

    let (status, approved) = call(
        &f.running,
        "project_requests.approve",
        json!({"id": request_id}),
        None,
    )
    .await;
    assert_eq!(status, 200, "{approved}");
    assert_eq!(approved["status"], "approved");
    let (status, promoted) = call(
        &f.running,
        "project_requests.promote",
        json!({"id": request_id}),
        None,
    )
    .await;
    assert_eq!(status, 200, "{promoted}");
    assert_eq!(promoted["scope_kind"], "project");
}

/// The convener right `seed/role-agents.json` declares for a manager role agent.
fn declared_convener_types(agent_key: &str) -> Value {
    const DECLARATION: &str = include_str!("../../../seed/role-agents.json");
    let declaration: Value =
        serde_json::from_str(DECLARATION).expect("the role-agent declaration parses");
    let agent = declaration["agents"]
        .as_array()
        .expect("agents")
        .iter()
        .find(|agent| agent["key"] == agent_key)
        .unwrap_or_else(|| panic!("{agent_key} is declared in seed/role-agents.json"));
    let types = agent["convener_meeting_types"].clone();
    assert!(
        types.as_array().is_some_and(|items| !items.is_empty()),
        "{agent_key} declares convener_meeting_types: {types}"
    );
    types
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn definition_convener_wired_from_seed_declaration_convenes() {
    let f = fixture().await;
    let (capability_id, agent_id) = definition_agent(&f.pg, &f.seeded).await;
    let project_types = declared_convener_types("project_manager");
    let programme_types = declared_convener_types("programme_manager");
    assert_eq!(project_types, json!(["project_definition"]));
    assert_eq!(programme_types, json!(["programme_definition"]));
    // The wiring path writes the declared `convener_meeting_types` onto the manager binding's
    // canonical key, preserving the run-action `authority` allowlist untouched. Assert the
    // stored binding meta carries that wiring shape and that the store's convener check reads
    // it (a binding naming the wrong meeting type does not convene).
    let authority = json!([
        "project_requests.definition_start",
        "project_requests.definition_synthesize",
    ]);
    let mut wired_bindings: Vec<(String, Uuid, Value, &str)> = Vec::new();
    for (role, types, expected_type, other_type) in [
        (
            "project_manager",
            project_types,
            "project_definition",
            "programme_definition",
        ),
        (
            "programme_manager",
            programme_types,
            "programme_definition",
            "project_definition",
        ),
    ] {
        let binding_id = seed_role_binding(
            &f.pg,
            &f.seeded,
            capability_id,
            agent_id,
            role,
            authority.clone(),
            Some(types.clone()),
        )
        .await;
        let stored_meta: Value =
            sqlx::query_scalar("SELECT meta FROM job_binding WHERE tenant_id = $1 AND id = $2")
                .bind(f.seeded.tenant_id)
                .bind(binding_id)
                .fetch_one(&f.pg.super_pool)
                .await
                .expect("the manager binding meta");
        assert_eq!(
            stored_meta["authority"], authority,
            "the run-action authority allowlist is preserved"
        );
        assert_eq!(
            stored_meta["convener_meeting_types"], types,
            "the canonical convener list is the seed/wiring meta shape"
        );
        assert!(
            conveyor_store::meetings::binding_convenes(&stored_meta, expected_type),
            "{role} binding meta convenes {expected_type}"
        );
        assert!(
            !conveyor_store::meetings::binding_convenes(&stored_meta, other_type),
            "{role} binding meta does not convene {other_type}"
        );
        wired_bindings.push((role.to_owned(), binding_id, types, expected_type));
    }
    for role in [
        "business_analyst",
        "solution_architect",
        "benefits_manager",
        "risk_manager",
    ] {
        seed_role_binding(
            &f.pg,
            &f.seeded,
            capability_id,
            agent_id,
            role,
            json!("*"),
            None,
        )
        .await;
    }

    let project_request = create_request(&f.running, &f.seeded, json!({})).await;
    let (status, body) = call(
        &f.running,
        "project_requests.definition_start",
        json!({"id": project_request, "list_id": f.list_id}),
        None,
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["meeting_type_key"], "project_definition");
    let (_, project_binding_id, _, _) = wired_bindings
        .iter()
        .find(|(role, ..)| role == "project_manager")
        .expect("the project manager binding was wired");
    assert_eq!(
        uuid_of(&body, "manager_binding_id"),
        *project_binding_id,
        "definition_start convenes with the wired project manager binding"
    );

    let programme_request =
        create_request(&f.running, &f.seeded, json!({"scope_kind": "programme"})).await;
    let (status, body) = call(
        &f.running,
        "project_requests.definition_start",
        json!({"id": programme_request, "list_id": f.list_id}),
        None,
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["meeting_type_key"], "programme_definition");
    let (_, programme_binding_id, _, _) = wired_bindings
        .iter()
        .find(|(role, ..)| role == "programme_manager")
        .expect("the programme manager binding was wired");
    assert_eq!(
        uuid_of(&body, "manager_binding_id"),
        *programme_binding_id,
        "definition_start convenes with the wired programme manager binding"
    );

    // Mutation-sensitive negative arm: a newer active project_manager binding without the
    // canonical convener right is refused on the default (no `manager_binding_id`) path, so
    // this test fails if the convener check stops reading the wired meta.
    let unentitled = seed_role_binding(
        &f.pg,
        &f.seeded,
        capability_id,
        agent_id,
        "project_manager",
        authority,
        None,
    )
    .await;
    sqlx::query(
        "UPDATE job_binding SET created_at = now() + interval '1 minute'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(unentitled)
    .execute(&f.pg.super_pool)
    .await
    .expect("make the unentitled binding newest");
    let refused_request = create_request(&f.running, &f.seeded, json!({})).await;
    let (status, body) = call(
        &f.running,
        "project_requests.definition_start",
        json!({"id": refused_request, "list_id": f.list_id}),
        None,
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "not_manager_convener", "{body}");
}

#[test]
fn binding_convenes_compares_meeting_type_names_trimmed_on_both_sides() {
    // Padded stored entries and padded looked-up key match (canonical and legacy shapes).
    assert!(conveyor_store::meetings::binding_convenes(
        &json!({"convener_meeting_types": ["  project_definition  "]}),
        "project_definition"
    ));
    assert!(conveyor_store::meetings::binding_convenes(
        &json!({"convener_meeting_types": "project_definition"}),
        "  project_definition  "
    ));
    assert!(conveyor_store::meetings::binding_convenes(
        &json!({"convener_meeting_types": [" other ", " project_definition "]}),
        " project_definition "
    ));
    assert!(conveyor_store::meetings::binding_convenes(
        &json!({"authority": ["cards.create", " programme_definition "]}),
        "programme_definition"
    ));
    assert!(conveyor_store::meetings::binding_convenes(
        &json!({"authority": "  *  "}),
        "project_definition"
    ));
    // Blank names and blank keys never convene.
    assert!(!conveyor_store::meetings::binding_convenes(
        &json!({"convener_meeting_types": ["   "]}),
        "project_definition"
    ));
    assert!(!conveyor_store::meetings::binding_convenes(
        &json!({"convener_meeting_types": "project_definition"}),
        "   "
    ));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn definition_start_accepts_padded_convener_meta() {
    let f = fixture().await;
    let (capability_id, agent_id) = definition_agent(&f.pg, &f.seeded).await;
    // Hand-written padded meta on the manager binding is compared trimmed.
    seed_role_binding(
        &f.pg,
        &f.seeded,
        capability_id,
        agent_id,
        "project_manager",
        json!([
            "project_requests.definition_start",
            "project_requests.definition_synthesize",
        ]),
        Some(json!(["  project_definition  ", " other_meeting "])),
    )
    .await;
    for role in ["business_analyst", "solution_architect", "risk_manager"] {
        seed_role_binding(
            &f.pg,
            &f.seeded,
            capability_id,
            agent_id,
            role,
            json!("*"),
            None,
        )
        .await;
    }
    let request_id = create_request(&f.running, &f.seeded, json!({})).await;
    let (status, body) = call(
        &f.running,
        "project_requests.definition_start",
        json!({"id": request_id, "list_id": f.list_id}),
        None,
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["meeting_type_key"], "project_definition");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn definition_surface_prefers_pending_linked_request_then_newest() {
    let f = fixture().await;
    let (capability_id, agent_id) = definition_agent(&f.pg, &f.seeded).await;
    seed_definition_panel(&f, capability_id, agent_id).await;

    // Older linked request with a pending definition approval.
    let older_id = create_request(&f.running, &f.seeded, json!({})).await;
    let older_uuid: Uuid = older_id.parse().expect("older request uuid");
    let older_started = invoke_as_manager(
        &f,
        "project_requests.definition_start",
        json!({"id": older_id, "list_id": f.list_id}),
    )
    .await
    .expect("older definition_start succeeds");
    assert_eq!(older_started.status, 201, "{}", older_started.body);
    let older_synthesized = invoke_as_manager(
        &f,
        "project_requests.definition_synthesize",
        json!({"id": older_id}),
    )
    .await
    .expect("older definition_synthesize succeeds");
    assert_eq!(older_synthesized.status, 201, "{}", older_synthesized.body);
    let older_approval = uuid_of(&older_synthesized.body["output"], "approval_id");

    // Newer request linked to the same project, with no definition approval yet.
    let newer_id = create_request(&f.running, &f.seeded, json!({})).await;
    let newer_uuid: Uuid = newer_id.parse().expect("newer request uuid");
    sqlx::query(
        "UPDATE project_request SET project_id = $3, updated_at = now() - interval '1 hour'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(older_uuid)
    .bind(f.project_id)
    .execute(&f.pg.super_pool)
    .await
    .expect("link and age the older request");
    sqlx::query(
        "UPDATE project_request SET project_id = $3, updated_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(newer_uuid)
    .bind(f.project_id)
    .execute(&f.pg.super_pool)
    .await
    .expect("link the newer request");

    // The project surface resolves the older request's pending approval; the newer linked
    // request with no approval does not hide it.
    let project_surface = hydrate(
        &f.pg,
        f.seeded.tenant,
        "definition",
        "project",
        f.project_id,
    )
    .await
    .expect("the project definition surface hydrates");
    assert!(
        project_surface
            .to_string()
            .contains(older_approval.to_string().as_str()),
        "the older linked request's pending approval is resolved: {project_surface}"
    );
    // A request subject stays request-scoped: the newer request shows no sibling approval.
    let newer_surface = hydrate(
        &f.pg,
        f.seeded.tenant,
        "definition",
        "project_request",
        newer_uuid,
    )
    .await
    .expect("the newer request surface hydrates");
    assert!(
        !newer_surface
            .to_string()
            .contains(older_approval.to_string().as_str()),
        "the newer request surface never shows the sibling approval: {newer_surface}"
    );

    // Start and synthesize the newer request too: with two pending linked approvals the newest
    // linked request wins deterministically.
    let newer_started = invoke_as_manager(
        &f,
        "project_requests.definition_start",
        json!({"id": newer_id, "list_id": f.list_id}),
    )
    .await
    .expect("newer definition_start succeeds");
    assert_eq!(newer_started.status, 201, "{}", newer_started.body);
    let newer_synthesized = invoke_as_manager(
        &f,
        "project_requests.definition_synthesize",
        json!({"id": newer_id}),
    )
    .await
    .expect("newer definition_synthesize succeeds");
    assert_eq!(newer_synthesized.status, 201, "{}", newer_synthesized.body);
    let newer_approval = uuid_of(&newer_synthesized.body["output"], "approval_id");
    assert_ne!(older_approval, newer_approval);
    sqlx::query(
        "UPDATE project_request SET updated_at = now() - interval '1 hour'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(older_uuid)
    .execute(&f.pg.super_pool)
    .await
    .expect("age the older request again");
    sqlx::query("UPDATE project_request SET updated_at = now() WHERE tenant_id = $1 AND id = $2")
        .bind(f.seeded.tenant_id)
        .bind(newer_uuid)
        .execute(&f.pg.super_pool)
        .await
        .expect("keep the newer request newest");

    let project_surface = hydrate(
        &f.pg,
        f.seeded.tenant,
        "definition",
        "project",
        f.project_id,
    )
    .await
    .expect("the project definition surface hydrates");
    let project_text = project_surface.to_string();
    assert!(
        project_text.contains(newer_approval.to_string().as_str()),
        "the newest linked pending approval is resolved: {project_surface}"
    );
    assert!(
        !project_text.contains(older_approval.to_string().as_str()),
        "only one pending approval is reported on the project surface: {project_surface}"
    );
    let older_surface = hydrate(
        &f.pg,
        f.seeded.tenant,
        "definition",
        "project_request",
        older_uuid,
    )
    .await
    .expect("the older request surface hydrates");
    assert!(
        older_surface
            .to_string()
            .contains(older_approval.to_string().as_str())
    );
    assert!(
        !older_surface
            .to_string()
            .contains(newer_approval.to_string().as_str())
    );
    let newer_surface = hydrate(
        &f.pg,
        f.seeded.tenant,
        "definition",
        "project_request",
        newer_uuid,
    )
    .await
    .expect("the newer request surface hydrates");
    assert!(
        newer_surface
            .to_string()
            .contains(newer_approval.to_string().as_str())
    );
    assert!(
        !newer_surface
            .to_string()
            .contains(older_approval.to_string().as_str())
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn promoted_programme_definition_surface_lists_definition_assets() {
    let f = fixture().await;
    let (capability_id, agent_id) = definition_agent(&f.pg, &f.seeded).await;
    seed_role_binding(
        &f.pg,
        &f.seeded,
        capability_id,
        agent_id,
        "programme_manager",
        json!([
            "project_requests.definition_start",
            "project_requests.definition_synthesize",
        ]),
        Some(json!("programme_definition")),
    )
    .await;
    for role in [
        "business_analyst",
        "solution_architect",
        "benefits_manager",
        "risk_manager",
    ] {
        seed_role_binding(
            &f.pg,
            &f.seeded,
            capability_id,
            agent_id,
            role,
            json!("*"),
            None,
        )
        .await;
    }
    let request_id =
        create_request(&f.running, &f.seeded, json!({"scope_kind": "programme"})).await;
    let started = invoke_as_manager(
        &f,
        "project_requests.definition_start",
        json!({"id": request_id, "list_id": f.list_id}),
    )
    .await
    .expect("definition_start succeeds");
    assert_eq!(started.status, 201, "{}", started.body);
    let synthesized = invoke_as_manager(
        &f,
        "project_requests.definition_synthesize",
        json!({"id": request_id}),
    )
    .await
    .expect("definition_synthesize succeeds");
    assert_eq!(synthesized.status, 201, "{}", synthesized.body);
    let approval_id = uuid_of(&synthesized.body["output"], "approval_id");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE tenant_id = $1 AND id = $2")
        .bind(f.seeded.tenant_id)
        .bind(approval_id)
        .execute(&f.pg.super_pool)
        .await
        .expect("approve the definition approval");
    let (status, approved) = call(
        &f.running,
        "project_requests.approve",
        json!({"id": request_id}),
        None,
    )
    .await;
    assert_eq!(status, 200, "{approved}");
    let (status, promoted) = call(
        &f.running,
        "project_requests.promote",
        json!({"id": request_id}),
        None,
    )
    .await;
    assert_eq!(status, 200, "{promoted}");
    assert_eq!(promoted["scope_kind"], "programme");
    let programme_uuid: Uuid = text(&promoted, "scope_id").parse().expect("programme uuid");

    // The post-promote programme-subject definition surface lists the definition assets the
    // request owns (they link by `project_request_id`, not by a scope column).
    let programme_definition = hydrate(
        &f.pg,
        f.seeded.tenant,
        "definition",
        "programme",
        programme_uuid,
    )
    .await
    .expect("the promoted programme's definition surface hydrates");
    let programme_text = programme_definition.to_string();
    for title in [
        "Programme brief",
        "Blueprint",
        "Benefits strategy",
        "Risk strategy",
    ] {
        assert!(
            programme_text.contains(title),
            "the programme definition surface lists {title:?}: {programme_text}"
        );
    }
    let request_uuid: Uuid = request_id.parse().expect("request uuid");
    let request_definition = hydrate(
        &f.pg,
        f.seeded.tenant,
        "definition",
        "project_request",
        request_uuid,
    )
    .await
    .expect("the request definition surface still hydrates after promotion");
    assert!(request_definition.to_string().contains("Programme brief"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn promoted_programme_outputs_surface_returns_the_linked_request_outputs() {
    let f = fixture().await;
    let request_id =
        create_request(&f.running, &f.seeded, json!({"scope_kind": "programme"})).await;
    let (status, approved) = call(
        &f.running,
        "project_requests.approve",
        json!({"id": request_id}),
        None,
    )
    .await;
    assert_eq!(status, 200, "{approved}");
    let (status, promoted) = call(
        &f.running,
        "project_requests.promote",
        json!({"id": request_id}),
        None,
    )
    .await;
    assert_eq!(status, 200, "{promoted}");
    assert_eq!(promoted["scope_kind"], "programme");
    let programme_id = text(&promoted, "scope_id");
    let programme_uuid: Uuid = programme_id.parse().expect("programme uuid");
    let programme_name: String =
        sqlx::query_scalar("SELECT name FROM programme WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(programme_uuid)
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("read the promoted programme name");

    // The outputs surface on a promoted programme reads the linked request's outputs instead of
    // returning a 404-shaped absence.
    let outputs_surface = hydrate(
        &f.pg,
        f.seeded.tenant,
        "outputs",
        "programme",
        programme_uuid,
    )
    .await
    .expect("the promoted programme's outputs surface hydrates");
    let outputs_title = outputs_surface["createSurface"]["components"]
        .as_array()
        .expect("outputs surface components")
        .iter()
        .find(|component| component["id"].as_str() == Some("title"))
        .and_then(|component| component["text"].as_str());
    assert_eq!(
        outputs_title,
        Some(programme_name.as_str()),
        "the outputs surface titles the programme: {outputs_surface}"
    );
    assert_eq!(
        outputs_deliverable_rows(&outputs_surface),
        vec![
            (
                "Business case".to_owned(),
                "expected".to_owned(),
                Some("one page".to_owned()),
            ),
            ("Delivery plan".to_owned(), "expected".to_owned(), None),
        ],
        "the programme outputs surface lists the linked request's exact deliverables: {outputs_surface}"
    );

    // `surfaces.show` returns the validated outputs pointer for the programme subject.
    let (status, shown) = call(
        &f.running,
        "surfaces.show",
        json!({"kind": "outputs", "subject_kind": "programme", "subject_id": programme_id}),
        None,
    )
    .await;
    assert_eq!(status, 200, "{shown}");
    assert_eq!(
        shown["surface_id"],
        format!("outputs:programme:{programme_id}")
    );

    // The request-scoped outputs surface still lists the same requested outputs.
    let request_uuid: Uuid = request_id.parse().expect("request uuid");
    let request_outputs = hydrate(
        &f.pg,
        f.seeded.tenant,
        "outputs",
        "project_request",
        request_uuid,
    )
    .await
    .expect("the request outputs surface hydrates");
    assert_eq!(
        outputs_deliverable_rows(&request_outputs),
        vec![
            (
                "Business case".to_owned(),
                "expected".to_owned(),
                Some("one page".to_owned()),
            ),
            ("Delivery plan".to_owned(), "expected".to_owned(), None),
        ],
        "the request outputs surface still lists the exact requested deliverables: {request_outputs}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn definition_approval_lookup_is_scoped_to_the_request() {
    let f = fixture().await;
    let (capability_id, agent_id) = definition_agent(&f.pg, &f.seeded).await;
    seed_definition_panel(&f, capability_id, agent_id).await;

    let first_id = create_request(&f.running, &f.seeded, json!({})).await;
    let first_uuid: Uuid = first_id.parse().expect("first request uuid");
    let first_started = invoke_as_manager(
        &f,
        "project_requests.definition_start",
        json!({"id": first_id, "list_id": f.list_id}),
    )
    .await
    .expect("first definition_start succeeds");
    assert_eq!(first_started.status, 201, "{}", first_started.body);
    let first_synthesized = invoke_as_manager(
        &f,
        "project_requests.definition_synthesize",
        json!({"id": first_id}),
    )
    .await
    .expect("first definition_synthesize succeeds");
    assert_eq!(first_synthesized.status, 201, "{}", first_synthesized.body);
    let first_approval = uuid_of(&first_synthesized.body["output"], "approval_id");

    let second_id = create_request(&f.running, &f.seeded, json!({})).await;
    let second_uuid: Uuid = second_id.parse().expect("second request uuid");
    let second_started = invoke_as_manager(
        &f,
        "project_requests.definition_start",
        json!({"id": second_id, "list_id": f.list_id}),
    )
    .await
    .expect("second definition_start succeeds");
    assert_eq!(second_started.status, 201, "{}", second_started.body);
    let second_synthesized = invoke_as_manager(
        &f,
        "project_requests.definition_synthesize",
        json!({"id": second_id}),
    )
    .await
    .expect("second definition_synthesize succeeds");
    assert_eq!(
        second_synthesized.status, 201,
        "{}",
        second_synthesized.body
    );
    let second_approval = uuid_of(&second_synthesized.body["output"], "approval_id");
    assert_ne!(first_approval, second_approval);

    // Both approvals carry the same `project_id` and the first request names that project; the
    // request linkage (`meta.project_request_id`) is what tells the sibling approvals apart.
    for approval in [first_approval, second_approval] {
        sqlx::query("UPDATE approval SET project_id = $3 WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant_id)
            .bind(approval)
            .bind(f.project_id)
            .execute(&f.pg.super_pool)
            .await
            .expect("stamp the approval's project_id");
    }
    sqlx::query("UPDATE project_request SET project_id = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(f.seeded.tenant_id)
        .bind(first_uuid)
        .bind(f.project_id)
        .execute(&f.pg.super_pool)
        .await
        .expect("stamp the first request's project_id");

    let first_surface = hydrate(
        &f.pg,
        f.seeded.tenant,
        "definition",
        "project_request",
        first_uuid,
    )
    .await
    .expect("the first request's definition surface hydrates");
    let first_text = first_surface.to_string();
    assert!(
        first_text.contains(first_approval.to_string().as_str()),
        "the first request surface shows its own approval: {first_surface}"
    );
    assert!(
        !first_text.contains(second_approval.to_string().as_str()),
        "the first request surface never shows the sibling request's approval: {first_surface}"
    );
    let second_surface = hydrate(
        &f.pg,
        f.seeded.tenant,
        "definition",
        "project_request",
        second_uuid,
    )
    .await
    .expect("the second request's definition surface hydrates");
    let second_text = second_surface.to_string();
    assert!(second_text.contains(second_approval.to_string().as_str()));
    assert!(!second_text.contains(first_approval.to_string().as_str()));

    let project_surface = hydrate(
        &f.pg,
        f.seeded.tenant,
        "definition",
        "project",
        f.project_id,
    )
    .await
    .expect("the project's definition surface hydrates");
    let project_text = project_surface.to_string();
    assert!(
        project_text.contains(first_approval.to_string().as_str()),
        "the project resolves the first request's approval: {project_surface}"
    );
    assert!(
        !project_text.contains(second_approval.to_string().as_str()),
        "the sibling approval never appears on the project surface: {project_surface}"
    );
}

#[test]
fn definition_inputs_are_closed_to_unknown_fields() {
    let schema = |name: &str| {
        registry()
            .get(name)
            .unwrap_or_else(|| panic!("{name} is missing"))
            .input_schema()
    };
    let start = validate_input(
        &schema("project_requests.definition_start"),
        &json!({
            "id": Uuid::now_v7(),
            "list_id": Uuid::now_v7(),
            "unexpected": true,
        }),
    );
    assert!(
        start
            .iter()
            .any(|error| error.code == "unknown_field" && error.field == "unexpected"),
        "{start:?}"
    );
    // The nested asset draft is closed too, so a misspelt asset field cannot reach the handler.
    let synth = validate_input(
        &schema("project_requests.definition_synthesize"),
        &json!({
            "id": Uuid::now_v7(),
            "unexpected": true,
            "assets": [{"kind": "charter", "extra": 1}],
        }),
    );
    assert!(
        synth
            .iter()
            .any(|error| error.code == "unknown_field" && error.field == "unexpected"),
        "{synth:?}"
    );
    assert!(
        synth
            .iter()
            .any(|error| error.code == "unknown_field" && error.field == "assets.0.extra"),
        "{synth:?}"
    );
}
