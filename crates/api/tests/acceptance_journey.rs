//! S7.4 — the conversation-surface acceptance journey (W6, tests only).
//!
//! One request travels the whole surface journey over the HTTP API with the scripted model stub
//! and the worker dispatch:
//!
//! `project_requests.create` → a seat conversation anchored to the `project_request` subject →
//! the manager seat shows the `intake` surface (`surfaces.show`) → `intake.submit` (partial: the
//! request stays `clarifying`) → a `project_request.clarify` approval shown as the `question`
//! surface and answered through `question.answer` (the clarification apply writes the missing
//! fields and proposes the request) → `project_requests.definition_start` (meeting, request
//! brief, expert panel cards and queued bound runs) → the worker drains the stub-provider runs →
//! `project_requests.definition_synthesize` (definition assets, WBS draft, pending
//! `project_request.definition` approval, live meeting with the deciding agenda item) → the
//! `definition` surface in the conversation → feedback revision (`definition_synthesize` with
//! feedback voids the first approval and re-raises) → `approvals.decide` by a distinct admin
//! (`dev:reviewer`; the requester cannot decide their own gate) → `project_requests.approve` →
//! `project_requests.promote` → read back the project, its autonomy ceiling, the
//! `project_deliverable` rows, the manager seat's facts and the `outputs` surface.
//!
//! The clarification question is opened through the `project_requests.clarify` action (not the
//! store helper) and its identical repeat proves CD-5.6 idempotency (same approval id, one
//! pending approval, one event). After `approve` and `promote` the update status guard is
//! asserted through `project_requests.update`: 409 `request_not_editable` (CD-5.5) for any
//! `If-Match`, current or stale.
//!
//! A second journey promotes a **programme**-scoped request: the same flow through the
//! `programme_definition` meeting and panel, then reads back the programme row, its autonomy
//! ceiling, the outputs on the request, the definition assets and the manager seat. The convener
//! meta is checked against the shape the wiring script writes, plus padded names (CD-5.7).
//!
//! The journey also asserts D93: zero `message` / `message_thread` rows across the flow. The
//! security checks are forged surface events (`422`), another user's conversation (`404`), and a
//! turn on a conversation bound to an unbound seat refused with its typed code and no model call
//! (the seat-less `ask` route refusal `seat_unresolved` is another workstream's route and is not
//! present at this base).
//!
//! Note on order: `definition_start` / `definition_synthesize` require the request to be
//! `draft` (`crates/actions/src/definition.rs::ensure_definition_ready`), and `approve` / `promote`
//! gate on an approved `project_request.definition` once a definition was started
//! (`crates/store/src/project_request.rs::ensure_definition_approved_tx`). The executable order is
//! therefore definition flow → `approvals.decide` → `project_requests.approve` → `promote`, not
//! `approve` before `definition_start`.
//!
//! `cargo test -p conveyor-api --test acceptance_journey`.

use crate::copilot;

use conveyor_domain::TenantId;
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store::actions::{NewDepartment, department_create};
use conveyor_store::begin_scoped;
use conveyor_store::copilot::resolve_conversation_seat_tx;
use conveyor_store::meetings::binding_convenes;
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
/// The second seeded admin — the distinct approver the requester exclusion requires.
const REVIEWER_TOKEN: &str = "dev:reviewer";

/// Serialises the two journeys: both bind the process-global
/// `CONVEYOR_EXTERNAL_INFERENCE_URL` to their own model stub (`copilot::boot`), so running them
/// concurrently in one test binary would send one journey's model calls to the other's queue.
static JOURNEY_MODEL_ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// One tenant with the catalogue, a conversational manager seat, the definition expert bindings
/// (manager convener + the three roles the size-m/moderate panel selects), and an unbound seat
/// position for the seat-less refusal.
struct Fixture {
    pg: copilot::support::Pg,
    tenant: TenantId,
    tenant_id: Uuid,
    user_id: Uuid,
    reviewer_id: Uuid,
    /// The seat position the journey conversation is bound to.
    seat: Uuid,
    /// A position whose active binding is still a draft (for the unbound-seat turn refusal).
    unbound_seat: Uuid,
    /// The active `project_manager` binding carrying the convener right.
    manager_binding: Uuid,
    /// The active `programme_manager` binding carrying the programme convener right.
    programme_binding: Uuid,
}

async fn create_position(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    title: &str,
    job_id: Uuid,
    binding_id: Uuid,
    holder_user_id: Option<Uuid>,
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
            holder_user_id,
            binding_id: Some(binding_id),
            title: title.to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("create position")
    .id
}

/// A definition capability + agent shared by the seeded role bindings (definition_meeting.rs).
async fn definition_agent(
    pg: &copilot::support::Pg,
    seeded: &copilot::support::Seeded,
) -> (Uuid, Uuid) {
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
/// `meta.convener_meeting_types` (the meeting-type convener right) — the `definition_meeting.rs`
/// helper.
async fn seed_role_binding(
    pg: &copilot::support::Pg,
    seeded: &copilot::support::Seeded,
    capability_id: Uuid,
    agent_id: Uuid,
    role: &str,
    authority: Value,
    convener_meeting_types: Option<Value>,
) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the role binding");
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
    let department = department_create(
        &mut tx,
        seeded.tenant,
        &NewDepartment {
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
    let release = job_release_publish_tx(&mut tx, seeded.tenant, job.id)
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
        &NewBinding {
            job_id: job.id,
            release_id: release.id,
            executor_kind: ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(agent_id),
            capability_id: Some(capability_id),
            meta: binding_meta,
            status: BindingStatus::Active,
        },
        &Registry::builtin(),
    )
    .await
    .expect("binding");
    tx.commit().await.expect("commit the role binding");
    binding.id
}

/// The convener right `seed/role-agents.json` declares for a manager role agent — the same
/// declaration the definition tests read and the wiring script (`apply-agent-wiring.py`) writes
/// onto the manager binding's `meta.convener_meeting_types` as a JSON array.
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

async fn fixture() -> Fixture {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = seeded.tenant;
    // The base dev catalogue + prompts, then the full export for `meeting_action` (the definition
    // meeting and expert cards' card type) and the project-type matrix.
    copilot::catalogue(&pg).await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the full catalogue export");
    conveyor_actions::board::matrix::clear_cache();

    let reviewer_id: Uuid =
        sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = 'dev:reviewer'")
            .fetch_one(&pg.super_pool)
            .await
            .expect("the seeded reviewer");

    // The conversational seat: a capability agent whose release pins `agent@1` and a
    // `surfaces.show` read grant, and its minted agent principal.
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
    let mut principal_tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the agent principal");
    let _agent_principal = conveyor_store::identity::ensure_agent_principal_tx(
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

    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scoped tx");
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
                "charter": "Run the conversation for the conversation's project_request subject.",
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
    let seat = create_position(
        &mut tx,
        tenant,
        "Programme manager",
        job.id,
        binding.id,
        Some(seeded.user_id),
        None,
    )
    .await;
    // `uq_position` is unique on (tenant, chain, scope, job, parent) NULLS NOT DISTINCT; the two
    // seats share one job and tenant scope, so a distinct parent edge keeps them distinct rows.
    let unbound_seat = create_position(
        &mut tx,
        tenant,
        "Unbound seat",
        job.id,
        draft_binding.id,
        None,
        Some(seat),
    )
    .await;
    tx.commit().await.expect("commit the seat fixture");

    // The definition bindings: manager conveners (`project_definition` / `programme_definition`,
    // carrying the seed-declared convener right the wiring script writes) + the deterministic
    // panel expert roles for a size m / complexity moderate request (the programme panel adds
    // `benefits_manager` on the `programme` scope).
    let (definition_capability, definition_agent_id) = definition_agent(&pg, &seeded).await;
    let manager_authority = json!([
        "project_requests.definition_start",
        "project_requests.definition_synthesize",
        "meetings.schedule",
        "meetings.open",
        "meetings.agenda_add",
        "meetings.invite",
        "cards.create",
        "cards.assign",
    ]);
    let manager_binding = seed_role_binding(
        &pg,
        &seeded,
        definition_capability,
        definition_agent_id,
        "project_manager",
        manager_authority.clone(),
        Some(declared_convener_types("project_manager")),
    )
    .await;
    let programme_binding = seed_role_binding(
        &pg,
        &seeded,
        definition_capability,
        definition_agent_id,
        "programme_manager",
        manager_authority,
        Some(declared_convener_types("programme_manager")),
    )
    .await;
    for role in [
        "business_analyst",
        "solution_architect",
        "risk_manager",
        "benefits_manager",
    ] {
        seed_role_binding(
            &pg,
            &seeded,
            definition_capability,
            definition_agent_id,
            role,
            json!("*"),
            None,
        )
        .await;
    }

    let tenant_id = seeded.tenant_id;
    let user_id = seeded.user_id;
    Fixture {
        pg,
        tenant,
        tenant_id,
        user_id,
        reviewer_id,
        seat,
        unbound_seat,
        manager_binding,
        programme_binding,
    }
}

async fn message_counts(pg: &copilot::support::Pg, tenant_id: Uuid) -> (i64, i64) {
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

async fn get_surface(
    running: &copilot::support::Running,
    token: &str,
    conversation: Uuid,
) -> (u16, Value) {
    running
        .http(
            Method::GET,
            &format!("/api/copilot/conversations/{conversation}/surface"),
            Some(token),
            &[],
            None,
        )
        .await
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

/// Run a turn whose scripted model calls `surfaces.show` for `(kind, subject_kind, subject_id)`
/// and then answers with text; returns the turn response and the deterministic surface id.
async fn turn_showing_surface(
    running: &copilot::support::Running,
    model: &copilot::Model,
    token: &str,
    conversation: Uuid,
    kind: &str,
    subject_kind: &str,
    subject_id: Uuid,
) -> (Value, String) {
    model.tool_call(
        "surfaces_show",
        json!({"kind": kind, "subject_kind": subject_kind, "subject_id": subject_id}),
    );
    model.text("Here is the surface.");
    let (status, body) = copilot::turn(running, token, conversation, "show the surface").await;
    assert_eq!(status, 201, "turn showing the {kind} surface: {body}");
    assert_eq!(body["turn"]["meta"]["status"], "completed", "{body}");
    let surface_id = format!("{kind}:{subject_kind}:{subject_id}");
    assert_eq!(
        body["turn"]["meta"]["surface"]["surface_id"], surface_id,
        "{body}"
    );
    (body, surface_id)
}

/// Run one journey future on an explicit 16 MiB thread and runtime stack.
///
/// The journey's future chains the registry-wide request path and the worker dispatch; in a
/// debug build those frames exceed tokio's 2 MiB default worker stack (the same overflow the
/// server runtime and `parity_http_mcp` raise the stack for).
fn run_journey<F, Fut>(make: F)
where
    F: FnOnce() -> Fut + Send + 'static,
    Fut: std::future::Future<Output = ()>,
{
    const STACK_BYTES: usize = 16 * 1024 * 1024;
    std::thread::Builder::new()
        .stack_size(STACK_BYTES)
        .spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .thread_stack_size(STACK_BYTES)
                .enable_all()
                .build()
                .expect("journey runtime");
            runtime.block_on(make());
        })
        .expect("journey thread")
        .join()
        .expect("journey thread");
}

#[test]
fn the_conversation_surface_acceptance_journey_runs_from_request_to_promoted_project() {
    run_journey(
        the_conversation_surface_acceptance_journey_runs_from_request_to_promoted_project_body,
    );
}

async fn the_conversation_surface_acceptance_journey_runs_from_request_to_promoted_project_body() {
    let _model_env = JOURNEY_MODEL_ENV.lock().await;
    let fx = fixture().await;
    assert_eq!(
        message_counts(&fx.pg, fx.tenant_id).await,
        (0, 0),
        "the fixture starts with zero message/message_thread rows"
    );
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;
    let worker_config = copilot::support::config(&fx.pg);

    // ── the definition meeting's board and active lane (cards.create needs a lane) ───────
    let list_id = active_lane(&running).await;

    // ── 1. project_requests.create ──────────────────────────────────────────────────────
    // `requested_by` is the requesting user (`fx.user_id`, the manager seat's holder). The
    // clarification question is raised below through `project_requests.clarify` by the distinct
    // reviewer (`dev:reviewer`); separation of duties keys off the question approval's
    // `approval.requested_by` (the clarify caller — requests.rs:759), not the request owner, so
    // the requesting user who answers it on the question surface is allowed to decide.
    let (status, created) = running
        .invoke(
            "project_requests.create",
            TOKEN,
            json!({
                "external_ref": format!("REQ-{}", Uuid::now_v7().simple()),
                "external_origin": "test",
                "payload": {"title": "Customer portal"},
                "requested_by": fx.user_id.to_string(),
                "scope_kind": "project",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create the project request: {created}");
    let request_out = output(&created).clone();
    assert_eq!(
        request_out["requested_by"],
        json!(fx.user_id.to_string()),
        "the request records its requesting user: {request_out}"
    );
    let request_id: Uuid = request_out["id"]
        .as_str()
        .expect("request id")
        .parse()
        .expect("request uuid");
    assert_eq!(request_out["status"], "draft", "{request_out}");
    assert_eq!(request_out["stage"], "opened", "{request_out}");
    let request_version_before: i64 =
        sqlx::query_scalar("SELECT version FROM project_request WHERE tenant_id = $1 AND id = $2")
            .bind(fx.tenant_id)
            .bind(request_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("read the created request version");

    // ── 2. conversation anchored to the project_request subject and the manager seat ─────
    let (status, conversation_body) = running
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
    assert_eq!(
        status, 201,
        "create the seat conversation: {conversation_body}"
    );
    let conversation = Uuid::parse_str(conversation_body["id"].as_str().expect("conversation id"))
        .expect("conversation uuid");

    // ── 3. the manager seat shows the intake surface ──────────────────────────────────────
    let (_turn, intake_surface_id) = turn_showing_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "intake",
        "project_request",
        request_id,
    )
    .await;
    assert_eq!(
        intake_surface_id,
        format!("intake:project_request:{request_id}")
    );
    let (status, hydrated) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{hydrated}");
    assert_eq!(
        hydrated["surface"]["surface_id"],
        intake_surface_id.as_str(),
        "{hydrated}"
    );
    assert_eq!(hydrated["surface"]["kind"], "intake", "{hydrated}");
    assert_eq!(
        hydrated["surface"]["subject_kind"], "project_request",
        "{hydrated}"
    );
    assert_eq!(
        hydrated["surface"]["subject_id"],
        json!(request_id),
        "{hydrated}"
    );
    let intake_document = &hydrated["surface"]["document"];
    assert_eq!(
        intake_document["createSurface"]["surfaceId"],
        intake_surface_id.as_str(),
        "{intake_document}"
    );
    assert_eq!(
        intake_document["createSurface"]["dataModel"]["stage"], "opened",
        "{intake_document}"
    );
    let intake_components = intake_document["createSurface"]["components"]
        .as_array()
        .expect("intake components");
    assert!(
        intake_components.iter().any(|component| {
            component["id"] == "submit"
                && component["component"] == "Button"
                && component["action"]["event"]["name"] == "submit"
        }),
        "the intake surface declares the submit button: {intake_components:?}"
    );

    // ── security: another user's conversation is 404 and forged events are 422 ───────────
    let _dave = copilot::member(&fx.pg, fx.tenant_id, "dave", "admin").await;
    let (status, body) = get_surface(&running, "dev:dave", conversation).await;
    assert_eq!(
        status, 404,
        "another user's surface read is the absent-conversation 404: {body}"
    );
    let (status, body) = post_action(
        &running,
        "dev:dave",
        conversation,
        json!({
            "surface_id": intake_surface_id,
            "name": "submit",
            "source_component_id": "submit",
            "context": {"objective": "Hijacked by another user"}
        }),
    )
    .await;
    assert_eq!(
        status, 404,
        "another user's surface action is the absent-conversation 404: {body}"
    );

    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": intake_surface_id,
            "name": "delete",
            "source_component_id": "submit",
            "context": {}
        }),
    )
    .await;
    assert_eq!(status, 422, "an undeclared surface event: {body}");
    assert_eq!(body["type"], "unknown_surface_action", "{body}");
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": format!("intake:project_request:{}", Uuid::now_v7()),
            "name": "submit",
            "source_component_id": "submit",
            "context": {"objective": "A forged surface"}
        }),
    )
    .await;
    assert_eq!(status, 422, "a stale/foreign surface id: {body}");
    assert_eq!(body["type"], "surface_mismatch", "{body}");
    assert_eq!(
        copilot::invocations(&fx.pg, fx.tenant_id, "project_requests.update").await,
        0,
        "the refused surface events invoke no update"
    );
    let request_version_after_forged: i64 =
        sqlx::query_scalar("SELECT version FROM project_request WHERE tenant_id = $1 AND id = $2")
            .bind(fx.tenant_id)
            .bind(request_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("read the request version");
    assert_eq!(
        request_version_after_forged, request_version_before,
        "refused surface events write nothing"
    );

    // ── 4. surface action intake.submit (partial: objective + outputs; stays clarifying) ──
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": intake_surface_id,
            "name": "submit",
            "source_component_id": "submit",
            "context": {
                "objective": "Launch the customer portal",
                "size_estimate": [],
                "complexity": null,
                "autonomy": null,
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
    assert_eq!(status, 200, "intake.submit: {body}");
    assert_eq!(body["action"], "submit", "{body}");
    assert_eq!(body["result"], "decision", "{body}");
    let submitted = &body["project_request"];
    assert_eq!(submitted["id"], json!(request_id.to_string()), "{body}");
    assert_eq!(
        submitted["objective"], "Launch the customer portal",
        "{body}"
    );
    assert_eq!(submitted["status"], "draft", "{body}");
    assert_eq!(
        submitted["stage"], "clarifying",
        "an incomplete intake stays clarifying: {body}"
    );
    assert!(submitted["size_estimate"].is_null(), "{body}");
    let output_titles: Vec<&str> = submitted["outputs"]
        .as_array()
        .expect("outputs")
        .iter()
        .map(|row| row["title"].as_str().expect("output title"))
        .collect();
    assert_eq!(output_titles, ["Business case", "Delivery plan"], "{body}");
    assert_eq!(
        copilot::invocations(&fx.pg, fx.tenant_id, "project_requests.update").await,
        1,
        "exactly one update was invoked"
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
        "intake.submit runs project_requests.update as the signed-in caller"
    );

    // ── 5. clarification approval project_request.clarify answered on the question surface ─
    let missing = vec![
        "size_estimate".to_owned(),
        "complexity".to_owned(),
        "autonomy".to_owned(),
        "stage".to_owned(),
    ];
    let clarify_question = "What is the size, complexity, autonomy and stage of this request?";
    let clarify_input = json!({
        "id": request_id.to_string(),
        "missing_fields": missing,
        "question": clarify_question,
    });
    let (status, clarified) = running
        .invoke(
            "project_requests.clarify",
            REVIEWER_TOKEN,
            clarify_input.clone(),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "project_requests.clarify: {clarified}");
    let clarified_out = output(&clarified);
    assert_eq!(
        clarified_out["gate"], "project_request.clarify",
        "{clarified}"
    );
    assert_eq!(
        clarified_out["kind"], "project_request.clarify",
        "{clarified}"
    );
    assert_eq!(clarified_out["status"], "pending", "{clarified}");
    assert_eq!(
        clarified_out["target"],
        format!("project_request:{request_id}"),
        "{clarified}"
    );
    assert_eq!(
        clarified_out["requested_by"],
        json!(fx.reviewer_id.to_string()),
        "the approval is requested by the clarify caller, not the request owner: {clarified}"
    );
    let clarify_id: Uuid = clarified_out["id"]
        .as_str()
        .expect("clarification approval id")
        .parse()
        .expect("clarification approval uuid");
    let (clarify_rows, clarify_events): (i64, i64) = (
        sqlx::query_scalar(
            "SELECT count(*) FROM approval
              WHERE tenant_id = $1 AND kind = 'project_request.clarify'",
        )
        .bind(fx.tenant_id)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("count the clarification approvals"),
        sqlx::query_scalar(
            "SELECT count(*) FROM event
              WHERE tenant_id = $1 AND aggregate_type = 'project_request'
                AND aggregate_id = $2 AND type = 'project_request.clarify_requested'",
        )
        .bind(fx.tenant_id)
        .bind(request_id)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("count the clarify_requested events"),
    );
    assert_eq!(clarify_rows, 1, "the clarify action opened one approval");
    assert_eq!(
        clarify_events, 1,
        "the clarify action announced one question"
    );

    // CD-5.6: an identical repeat returns the existing pending approval — no second approval
    // row and no second event.
    let (status, repeated) = running
        .invoke(
            "project_requests.clarify",
            REVIEWER_TOKEN,
            clarify_input,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 200,
        "an identical repeat of project_requests.clarify: {repeated}"
    );
    assert_eq!(
        output(&repeated)["id"],
        json!(clarify_id.to_string()),
        "CD-5.6: an identical repeat returns the same pending approval id: {repeated}"
    );
    let pending_clarifications: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval
          WHERE tenant_id = $1 AND kind = 'project_request.clarify' AND status = 'pending'",
    )
    .bind(fx.tenant_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("count pending clarification approvals");
    assert_eq!(
        pending_clarifications, 1,
        "CD-5.6: the repeat opened no duplicate pending clarification approval"
    );
    let clarify_rows_after: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval
          WHERE tenant_id = $1 AND kind = 'project_request.clarify'",
    )
    .bind(fx.tenant_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("count the clarification approvals after the repeat");
    assert_eq!(
        clarify_rows_after, 1,
        "CD-5.6: no second approval row was inserted"
    );
    let clarify_events_after: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND aggregate_type = 'project_request'
            AND aggregate_id = $2 AND type = 'project_request.clarify_requested'",
    )
    .bind(fx.tenant_id)
    .bind(request_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("count the clarify_requested events after the repeat");
    assert_eq!(
        clarify_events_after, 1,
        "CD-5.6: the repeat emitted no new event"
    );

    let (_turn, question_surface_id) = turn_showing_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "question",
        "project_request",
        request_id,
    )
    .await;
    assert_eq!(
        question_surface_id,
        format!("question:project_request:{request_id}")
    );
    let (status, hydrated) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{hydrated}");
    assert_eq!(hydrated["surface"]["kind"], "question", "{hydrated}");
    let question_document = &hydrated["surface"]["document"];
    assert!(
        question_document
            .to_string()
            .contains("What is the size, complexity, autonomy and stage of this request?"),
        "the question surface shows the clarification prompt: {question_document}"
    );
    let answer_button = question_document["createSurface"]["components"]
        .as_array()
        .expect("question components")
        .iter()
        .find(|component| component["id"] == "answer")
        .expect("the answer button");
    assert_eq!(
        answer_button["action"]["event"]["context"]["approval_id"],
        json!(clarify_id.to_string()),
        "the answer button declares the clarification approval: {answer_button}"
    );
    assert_eq!(
        answer_button["action"]["event"]["context"]["size_estimate"],
        json!({"@path": "/size_estimate"}),
        "{answer_button}"
    );

    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": question_surface_id,
            "name": "answer",
            "source_component_id": "answer",
            "context": {
                "size_estimate": "m",
                "complexity": "moderate",
                "autonomy": "approval",
                "stage": "proposed",
                "answer": "Size M, moderate complexity, approval autonomy"
            }
        }),
    )
    .await;
    assert_eq!(status, 200, "question.answer: {body}");
    assert_eq!(body["result"], "decision", "{body}");
    assert_eq!(
        body["approval"]["id"],
        json!(clarify_id.to_string()),
        "{body}"
    );
    assert_eq!(body["approval"]["status"], "approved", "{body}");
    let (decision, note, item_decisions): (String, String, Option<Value>) = sqlx::query_as(
        "SELECT decision, note, item_decisions FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(fx.tenant_id)
    .bind(clarify_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the clarification decision");
    assert_eq!(decision, "approve");
    assert_eq!(note, "Size M, moderate complexity, approval autonomy");
    assert_eq!(
        item_decisions,
        Some(json!({
            "size_estimate": "m",
            "complexity": "moderate",
            "autonomy": "approval",
            "stage": "proposed"
        })),
        "one item decision per declared clarification field"
    );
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
    .expect("read the clarified request");
    assert_eq!(objective.as_deref(), Some("Launch the customer portal"));
    assert_eq!(size_estimate.as_deref(), Some("m"));
    assert_eq!(complexity.as_deref(), Some("moderate"));
    assert_eq!(autonomy.as_deref(), Some("approval"));
    assert_eq!(stage, "proposed", "the clarification completed the intake");
    assert_eq!(status_col, "draft");
    let request_version: i64 =
        sqlx::query_scalar("SELECT version FROM project_request WHERE tenant_id = $1 AND id = $2")
            .bind(fx.tenant_id)
            .bind(request_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("read the clarified request version");
    assert_eq!(
        request_version, 3,
        "create + intake.submit + clarification apply"
    );
    assert_eq!(
        message_counts(&fx.pg, fx.tenant_id).await,
        (0, 0),
        "the intake and clarification write no message rows"
    );

    // ── 6. project_requests.definition_start: meeting, brief, panel cards and bound runs ──
    let (status, started) = running
        .invoke(
            "project_requests.definition_start",
            TOKEN,
            json!({
                "id": request_id.to_string(),
                "list_id": list_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "project_requests.definition_start: {started}");
    let start = output(&started).clone();
    let meeting_id_text = start["meeting_id"].as_str().expect("meeting id").to_owned();
    let meeting_id: Uuid = meeting_id_text.parse().expect("meeting uuid");
    let meeting_card_id: Uuid = start["meeting_card_id"]
        .as_str()
        .expect("meeting card id")
        .parse()
        .expect("meeting card uuid");
    let brief_artifact_id: Uuid = start["brief_artifact_id"]
        .as_str()
        .expect("brief artifact id")
        .parse()
        .expect("brief artifact uuid");
    let brief_asset_id: Uuid = start["brief_asset_id"]
        .as_str()
        .expect("brief asset id")
        .parse()
        .expect("brief asset uuid");
    assert_eq!(start["meeting_type_key"], "project_definition");
    assert_eq!(
        start["manager_binding_id"],
        json!(fx.manager_binding.to_string()),
        "the manager binding convenes the definition: {start}"
    );
    let panel = start["panel"].as_array().expect("panel");
    let panel_roles: Vec<&str> = panel
        .iter()
        .filter_map(|member| member["role"].as_str())
        .collect();
    assert_eq!(
        panel_roles,
        ["business_analyst", "solution_architect", "risk_manager"],
        "the deterministic panel for size m / complexity moderate: {start}"
    );

    let mut run_ids: Vec<Uuid> = Vec::with_capacity(panel.len());
    for member in panel {
        let binding_id: Uuid = member["job_binding_id"]
            .as_str()
            .expect("panel binding id")
            .parse()
            .expect("binding uuid");
        let card_id: Uuid = member["card_id"]
            .as_str()
            .expect("panel card id")
            .parse()
            .expect("card uuid");
        let run_id: Uuid = member["run_id"]
            .as_str()
            .expect("panel run id")
            .parse()
            .expect("run uuid");
        run_ids.push(run_id);
        let run_row: (String, Option<Uuid>) = sqlx::query_as(
            "SELECT status, job_binding_id FROM run WHERE tenant_id = $1 AND id = $2",
        )
        .bind(fx.tenant_id)
        .bind(run_id)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("the panel run");
        assert_eq!(run_row.0, "queued", "the bound panel run starts queued");
        assert_eq!(run_row.1, Some(binding_id));
        let card_row: (Option<Uuid>, Value, String) = sqlx::query_as(
            "SELECT c.job_binding_id, c.meta, ct.code
               FROM card c
               JOIN card_type ct ON ct.id = c.card_type_id AND ct.tenant_id = c.tenant_id
              WHERE c.tenant_id = $1 AND c.id = $2",
        )
        .bind(fx.tenant_id)
        .bind(card_id)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("the panel card");
        assert_eq!(
            card_row.0,
            Some(binding_id),
            "the card is assigned to the expert binding"
        );
        assert_eq!(card_row.2, "meeting_action");
        assert_eq!(
            card_row.1["project_request_id"],
            json!(request_id.to_string())
        );
    }
    let (meeting_status, meeting_key, meeting_card): (String, String, Uuid) = sqlx::query_as(
        "SELECT m.status, t.key, m.card_id
           FROM meeting m
           JOIN meeting_type t ON t.id = m.meeting_type_id AND t.tenant_id = m.tenant_id
          WHERE m.tenant_id = $1 AND m.id = $2",
    )
    .bind(fx.tenant_id)
    .bind(meeting_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the definition meeting");
    assert_eq!(meeting_status, "scheduled");
    assert_eq!(meeting_key, "project_definition");
    assert_eq!(meeting_card, meeting_card_id);
    let brief_meta: Value = sqlx::query_scalar(
        "SELECT meta FROM architecture_artifact WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.tenant_id)
    .bind(brief_artifact_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the request brief artefact");
    assert_eq!(brief_meta["role"], "definition_brief");
    assert_eq!(
        brief_meta["project_request_id"],
        json!(request_id.to_string())
    );
    assert_eq!(brief_meta["meeting_id"], json!(meeting_id_text.as_str()));
    let brief_asset_meta: Value =
        sqlx::query_scalar("SELECT meta FROM governed_asset WHERE tenant_id = $1 AND id = $2")
            .bind(fx.tenant_id)
            .bind(brief_asset_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("the brief governed asset");
    assert_eq!(brief_asset_meta["role"], "request_brief");
    let attendance: Vec<(String, String, Uuid)> = sqlx::query_as(
        "SELECT participant_kind, seat, participant_id
           FROM meeting_attendance
          WHERE tenant_id = $1 AND meeting_id = $2",
    )
    .bind(fx.tenant_id)
    .bind(meeting_id)
    .fetch_all(&fx.pg.super_pool)
    .await
    .expect("the meeting attendance");
    assert!(
        attendance
            .iter()
            .any(|(kind, seat, id)| kind == "job_binding"
                && seat == "chair"
                && *id == fx.manager_binding),
        "the manager binding is the chair: {attendance:?}"
    );
    assert!(
        attendance
            .iter()
            .any(|(kind, seat, id)| kind == "app_user" && seat == "member" && *id == fx.user_id),
        "the requesting user is invited: {attendance:?}"
    );

    // ── 7. the stub provider answers, the worker drains the bound runs ──────────────────
    for _ in &run_ids {
        model.text("Expert contribution draft");
    }
    for run_id in &run_ids {
        conveyor_server::worker::run_kind(
            &fx.pg.runtime,
            &worker_config,
            None,
            fx.tenant,
            "run.execute",
            &json!({"run_id": run_id.to_string()}),
        )
        .await
        .expect("the worker drains the panel run");
        let (status, class, message): (String, Option<String>, Option<String>) = sqlx::query_as(
            "SELECT status, error_class, error_message FROM run
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(fx.tenant_id)
        .bind(*run_id)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("read the executed run");
        assert_eq!(
            status, "succeeded",
            "run {run_id} succeeds under the stub provider: {class:?} {message:?}"
        );
        let documents: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM document
              WHERE tenant_id = $1 AND meta->>'run_id' = $2",
        )
        .bind(fx.tenant_id)
        .bind(run_id.to_string())
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("count the contribution documents");
        assert_eq!(documents, 1, "run {run_id} wrote one draft document");
    }

    // ── 8. project_requests.definition_synthesize: assets, WBS, approval, meeting, surfaces ─
    let (status, synthesized) = running
        .invoke(
            "project_requests.definition_synthesize",
            TOKEN,
            json!({"id": request_id.to_string()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 201,
        "project_requests.definition_synthesize: {synthesized}"
    );
    let synth = output(&synthesized).clone();
    let first_approval: Uuid = synth["approval_id"]
        .as_str()
        .expect("first approval id")
        .parse()
        .expect("approval uuid");
    let wbs_document_id: Uuid = synth["wbs_document_id"]
        .as_str()
        .expect("wbs document id")
        .parse()
        .expect("wbs document uuid");
    let agenda_item_id = synth["agenda_item_id"]
        .as_str()
        .expect("agenda item id")
        .to_owned();
    assert_eq!(synth["approval_status"], "pending", "{synth}");
    assert_eq!(synth["revised"], false, "{synth}");
    assert_eq!(
        synth["outputs"],
        json!(["Business case", "Delivery plan"]),
        "{synth}"
    );
    let asset_kinds: Vec<&str> = synth["assets"]
        .as_array()
        .expect("assets")
        .iter()
        .filter_map(|asset| asset["kind"].as_str())
        .collect();
    assert_eq!(
        asset_kinds,
        ["charter", "blueprint", "risk_strategy"],
        "the default definition assets for the project panel: {synth}"
    );
    let contributions = synth["contributions"].as_array().expect("contributions");
    assert_eq!(contributions.len(), 3);
    assert!(
        contributions
            .iter()
            .all(|row| row["contributed"] == true && row["run_status"] == "succeeded"),
        "every expert contribution was collected: {contributions:?}"
    );
    assert_eq!(synth["definition_surface"]["kind"], "definition");
    assert_eq!(
        synth["definition_surface"]["subject_kind"],
        "project_request"
    );
    assert_eq!(
        synth["definition_surface"]["subject_id"],
        json!(request_id.to_string())
    );
    assert_eq!(synth["meeting_surface"]["kind"], "meeting");
    assert_eq!(synth["meeting_surface"]["subject_kind"], "meeting");
    assert_eq!(
        synth["meeting_surface"]["subject_id"],
        json!(meeting_id_text.as_str())
    );

    let (approval_kind, approval_status_db, approval_meta): (String, String, Value) =
        sqlx::query_as("SELECT kind, status, meta FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(fx.tenant_id)
            .bind(first_approval)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("the definition approval");
    assert_eq!(approval_kind, "project_request.definition");
    assert_eq!(approval_status_db, "pending");
    assert_eq!(
        approval_meta["project_request_id"],
        json!(request_id.to_string())
    );
    assert_eq!(approval_meta["meeting_id"], json!(meeting_id_text.as_str()));

    let meeting_status: String =
        sqlx::query_scalar("SELECT status FROM meeting WHERE tenant_id = $1 AND id = $2")
            .bind(fx.tenant_id)
            .bind(meeting_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("the meeting status");
    assert_eq!(
        meeting_status, "live",
        "synthesize opens the definition meeting"
    );
    let agenda: Vec<(Uuid, String, Uuid, Option<String>)> = sqlx::query_as(
        "SELECT id, resolved_kind, resolved_id, outcome
           FROM meeting_agenda_item
          WHERE tenant_id = $1 AND meeting_id = $2
          ORDER BY sequence",
    )
    .bind(fx.tenant_id)
    .bind(meeting_id)
    .fetch_all(&fx.pg.super_pool)
    .await
    .expect("the meeting agenda");
    assert_eq!(agenda.len(), 1);
    assert_eq!(agenda[0].0.to_string(), agenda_item_id);
    assert_eq!(agenda[0].1, "approval");
    assert_eq!(agenda[0].2, first_approval);
    assert!(agenda[0].3.is_none());
    let asset_links: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM governed_asset
          WHERE tenant_id = $1
            AND meta->>'role' = 'definition_asset'
            AND meta->>'project_request_id' = $2",
    )
    .bind(fx.tenant_id)
    .bind(request_id.to_string())
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("count definition assets");
    assert_eq!(asset_links, 3);
    let wbs_category: Option<String> =
        sqlx::query_scalar("SELECT category FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(fx.tenant_id)
            .bind(wbs_document_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("the WBS draft document");
    assert_eq!(wbs_category.as_deref(), Some("project-wbs"));

    // ── 9. the definition surface in the manager conversation ───────────────────────────
    let (_turn, definition_surface_id) = turn_showing_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "definition",
        "project_request",
        request_id,
    )
    .await;
    assert_eq!(
        definition_surface_id,
        format!("definition:project_request:{request_id}")
    );
    let (status, hydrated) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{hydrated}");
    assert_eq!(hydrated["surface"]["kind"], "definition", "{hydrated}");
    let definition_document = &hydrated["surface"]["document"];
    let definition_text = definition_document.to_string();
    assert!(
        definition_text.contains(&first_approval.to_string()),
        "the definition surface carries the pending approval id: {definition_document}"
    );
    assert!(
        definition_text.contains("Business case") && definition_text.contains("Delivery plan"),
        "the definition surface lists the outputs: {definition_document}"
    );
    let approve_button = definition_document["createSurface"]["components"]
        .as_array()
        .expect("definition components")
        .iter()
        .find(|component| component["id"] == "approve")
        .expect("the approve button");
    assert_eq!(approve_button["action"]["event"]["name"], "approve");
    assert_eq!(
        approve_button["action"]["event"]["context"]["approval_id"],
        json!(first_approval.to_string()),
        "the approve button declares the pending definition approval: {approve_button}"
    );

    // ── 10. feedback/revise: the first approval is voided and a second one is raised ─────
    let (status, revised) = running
        .invoke(
            "project_requests.definition_synthesize",
            TOKEN,
            json!({
                "id": request_id.to_string(),
                "feedback": "Tighten the scope to phase one",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "the feedback revision: {revised}");
    let revised_out = output(&revised).clone();
    let second_approval: Uuid = revised_out["approval_id"]
        .as_str()
        .expect("second approval id")
        .parse()
        .expect("approval uuid");
    assert_ne!(second_approval, first_approval);
    assert_eq!(revised_out["revised"], true, "{revised_out}");
    let first_status: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(fx.tenant_id)
            .bind(first_approval)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("the superseded approval");
    assert_eq!(first_status, "voided");
    let agenda: Vec<(Uuid, Uuid, Option<String>)> = sqlx::query_as(
        "SELECT id, resolved_id, outcome
           FROM meeting_agenda_item
          WHERE tenant_id = $1 AND meeting_id = $2
          ORDER BY sequence",
    )
    .bind(fx.tenant_id)
    .bind(meeting_id)
    .fetch_all(&fx.pg.super_pool)
    .await
    .expect("the revised agenda");
    assert_eq!(agenda.len(), 2);
    assert_eq!(agenda[0].1, first_approval);
    assert_eq!(agenda[0].2.as_deref(), Some("deferred"));
    assert_eq!(agenda[1].1, second_approval);
    assert!(agenda[1].2.is_none());
    let feedback_comments: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM comment
          WHERE tenant_id = $1 AND card_id = $2 AND body LIKE '%Tighten the scope to phase one%'",
    )
    .bind(fx.tenant_id)
    .bind(meeting_card_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("count the meeting-card feedback comments");
    assert_eq!(feedback_comments, 1);

    // The same pointer re-hydrates the revised definition: the new approval id replaces the
    // voided one.
    let (status, hydrated) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{hydrated}");
    let revised_text = hydrated["surface"]["document"].to_string();
    assert!(
        revised_text.contains(&second_approval.to_string()),
        "the revised definition surface carries the re-raised approval: {hydrated}"
    );
    assert!(
        !revised_text.contains(&first_approval.to_string()),
        "the voided approval is gone from the definition surface: {hydrated}"
    );

    // ── 11. approvals.decide: a distinct admin approves the re-raised definition ────────
    // Until the definition is approved the request cannot be approved: the gate refuses.
    let (status, body) = running
        .invoke(
            "project_requests.approve",
            TOKEN,
            json!({"id": request_id.to_string()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 409,
        "approve before the definition decision: {body}"
    );
    assert_eq!(output(&body)["type"], "definition_pending", "{body}");

    let (status, decided) = running
        .invoke(
            "approvals.decide",
            REVIEWER_TOKEN,
            json!({
                "approval_id": second_approval.to_string(),
                "decision": "approve",
                "note": "The revised definition is approved",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.decide: {decided}");
    assert_eq!(
        output(&decided)["id"],
        json!(second_approval.to_string()),
        "{decided}"
    );
    assert_eq!(output(&decided)["status"], "approved", "{decided}");
    let approver: Uuid = sqlx::query_scalar(
        "SELECT approver_id FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(fx.tenant_id)
    .bind(second_approval)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the definition decision");
    assert_eq!(
        approver, fx.reviewer_id,
        "approved by the distinct reviewer, never the requester"
    );
    let second_status: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(fx.tenant_id)
            .bind(second_approval)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("the approved definition approval");
    assert_eq!(second_status, "approved");

    // ── 12. project_requests.approve → project_requests.promote ───────────────────────────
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
    assert_eq!(status, 200, "project_requests.approve: {approved}");
    assert_eq!(output(&approved)["status"], "approved", "{approved}");
    assert_eq!(output(&approved)["stage"], "accepted", "{approved}");

    // CD-5.5: an approved request is locked — `project_requests.update` refuses 409
    // `request_not_editable` before the version comparison, so both the current version and a
    // stale one are 409 (never 412) and nothing is written.
    let approved_version = output(&approved)["version"]
        .as_i64()
        .expect("the approved request version");
    for if_match in [format!("\"{approved_version}\""), "\"1\"".to_owned()] {
        let (status, body) = running
            .invoke(
                "project_requests.update",
                TOKEN,
                json!({
                    "id": request_id.to_string(),
                    "objective": "Edited after approval",
                }),
                Some(if_match.as_str()),
                None,
                None,
            )
            .await;
        assert_eq!(
            status, 409,
            "updating an approved request (If-Match {if_match}): {body}"
        );
        assert_eq!(body["type"], "request_not_editable", "{body}");
    }
    let (objective_after_refusals, version_after_refusals): (Option<String>, i64) = sqlx::query_as(
        "SELECT objective, version FROM project_request WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.tenant_id)
    .bind(request_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("read the approved request after the refused updates");
    assert_eq!(
        objective_after_refusals.as_deref(),
        Some("Launch the customer portal"),
        "a refused update leaves the objective unchanged"
    );
    assert_eq!(
        version_after_refusals, approved_version,
        "a refused update bumps no version"
    );

    let (status, promoted) = running
        .invoke(
            "project_requests.promote",
            TOKEN,
            json!({
                "id": request_id.to_string(),
                "title": "Customer portal project",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "project_requests.promote: {promoted}");
    let promoted_out = output(&promoted).clone();
    assert_eq!(promoted_out["scope_kind"], "project", "{promoted_out}");
    assert_eq!(
        promoted_out["request"]["status"], "promoted",
        "{promoted_out}"
    );
    let project_id_text = promoted_out["project_id"]
        .as_str()
        .expect("project id")
        .to_owned();
    let project_uuid: Uuid = project_id_text.parse().expect("project uuid");
    assert_eq!(
        promoted_out["scope_id"],
        json!(project_id_text.as_str()),
        "{promoted_out}"
    );

    // CD-5.5 after promote: the promoted request is locked too.
    let promoted_request_version = promoted_out["request"]["version"]
        .as_i64()
        .expect("the promoted request version");
    let promoted_if_match = format!("\"{promoted_request_version}\"");
    let (status, body) = running
        .invoke(
            "project_requests.update",
            TOKEN,
            json!({
                "id": request_id.to_string(),
                "objective": "Edited after promotion",
            }),
            Some(promoted_if_match.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "updating a promoted request: {body}");
    assert_eq!(body["type"], "request_not_editable", "{body}");

    // ── 13. read back the request, the project, its ceiling, deliverables and seat ───────
    let (status, fetched) = running
        .invoke(
            "project_requests.get",
            TOKEN,
            json!({"id": request_id.to_string()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "project_requests.get: {fetched}");
    let fetched = output(&fetched);
    assert_eq!(fetched["status"], "promoted", "{fetched}");
    assert_eq!(fetched["stage"], "accepted", "{fetched}");
    assert_eq!(fetched["scope_kind"], "project", "{fetched}");
    assert_eq!(
        fetched["scope_id"],
        json!(project_id_text.as_str()),
        "{fetched}"
    );
    assert_eq!(
        fetched["project_id"],
        json!(project_id_text.as_str()),
        "{fetched}"
    );
    let (status, project_view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project_id_text.as_str()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "projects.get: {project_view}");
    assert_eq!(
        output(&project_view)["project"]["name"],
        "Customer portal project",
        "{project_view}"
    );
    let (name, ceiling): (String, Option<String>) = sqlx::query_as(
        "SELECT name, autonomy_ceiling FROM project WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.tenant_id)
    .bind(project_uuid)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("read the promoted project");
    assert_eq!(name, "Customer portal project");
    assert_eq!(
        ceiling.as_deref(),
        Some("approval"),
        "promote writes the request's autonomy ceiling"
    );
    let deliverables: Vec<(String, String)> = sqlx::query_as(
        "SELECT name, kind FROM project_deliverable
          WHERE tenant_id = $1 AND project_id = $2
          ORDER BY name",
    )
    .bind(fx.tenant_id)
    .bind(project_uuid)
    .fetch_all(&fx.pg.super_pool)
    .await
    .expect("the promoted deliverables");
    assert_eq!(
        deliverables
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>(),
        ["Business case", "Delivery plan"]
    );
    assert!(
        deliverables
            .iter()
            .all(|(_, kind)| kind.as_str() == "output"),
        "each output became an output deliverable: {deliverables:?}"
    );

    // The manager seat still resolves and its facts now show the promoted request's values.
    let seat = {
        let mut tx = begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the seat read");
        let seat = resolve_conversation_seat_tx(&mut tx, fx.tenant, fx.seat)
            .await
            .expect("resolve the manager seat");
        tx.commit().await.expect("commit the seat read");
        seat
    };
    let compiled =
        conveyor_actions::prompt::compile_for_seat(&fx.pg.runtime, fx.tenant, conversation, &seat)
            .await
            .expect("the manager seat prompt compiles after promote");
    let seat_text = &compiled.prompt.text;
    for expected in [
        "objective: Launch the customer portal",
        "size_estimate: m",
        "complexity: moderate",
        "autonomy: approval",
        "outputs: Business case, Delivery plan",
        "stage: accepted",
    ] {
        assert!(
            seat_text.contains(expected),
            "the manager seat facts show {expected:?}: {seat_text}"
        );
    }

    // The manager seat shows the promoted project's outputs surface on the canvas.
    let (_turn, outputs_surface_id) = turn_showing_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "outputs",
        "project",
        project_uuid,
    )
    .await;
    assert_eq!(
        outputs_surface_id,
        format!("outputs:project:{project_uuid}")
    );
    let (status, hydrated) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{hydrated}");
    assert_eq!(hydrated["surface"]["kind"], "outputs", "{hydrated}");
    let outputs_text = hydrated["surface"]["document"].to_string();
    assert!(
        outputs_text.contains("Business case") && outputs_text.contains("Delivery plan"),
        "the outputs surface shows the promoted deliverables: {hydrated}"
    );

    // ── security: a turn on a conversation bound to an unbound seat is refused ──────────
    let hits_before = model.hits();
    let raw_conversation: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation (tenant_id, user_id, position_id, title)
         VALUES ($1, $2, $3, 'Unbound seat conversation') RETURNING id",
    )
    .bind(fx.tenant_id)
    .bind(fx.user_id)
    .bind(fx.unbound_seat)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("insert the unbound-seat conversation");
    let (status, body) = copilot::turn(&running, TOKEN, raw_conversation, "hello").await;
    assert_eq!(
        status, 409,
        "a conversation bound to an unbound seat is refused: {body}"
    );
    assert_eq!(body["type"], "seat_not_bound", "{body}");
    assert_eq!(
        model.hits(),
        hits_before,
        "a refused seat turn never calls the model"
    );

    // D93: no cross-seat message path was written anywhere in the journey.
    assert_eq!(
        message_counts(&fx.pg, fx.tenant_id).await,
        (0, 0),
        "the whole journey writes zero message and message_thread rows"
    );
}

/// Create a delivery project, read its board and return the active lane id `cards.create` needs.
async fn active_lane(running: &copilot::support::Running) -> String {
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
    assert_eq!(
        status, 201,
        "create the definition board's project: {created}"
    );
    let board_project_id = output(&created)["id"]
        .as_str()
        .expect("project id")
        .to_owned();
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": board_project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "read the project: {view}");
    let board_id = output(&view)["boards"][0]["id"]
        .as_str()
        .expect("board id")
        .to_owned();
    let (status, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "read the board: {board}");
    output(&board)["lists"]
        .as_array()
        .expect("the board's lanes")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .expect("an active lane")["list"]["id"]
        .as_str()
        .expect("lane id")
        .to_owned()
}

#[test]
fn the_conversation_surface_acceptance_journey_promotes_a_programme_request() {
    run_journey(the_conversation_surface_acceptance_journey_promotes_a_programme_request_body);
}

async fn the_conversation_surface_acceptance_journey_promotes_a_programme_request_body() {
    let _model_env = JOURNEY_MODEL_ENV.lock().await;
    let fx = fixture().await;
    assert_eq!(
        message_counts(&fx.pg, fx.tenant_id).await,
        (0, 0),
        "the fixture starts with zero message/message_thread rows"
    );
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fx.pg, &model).await;
    let worker_config = copilot::support::config(&fx.pg);

    // ── the definition meeting's board and active lane (cards.create needs a lane) ───────
    let list_id = active_lane(&running).await;

    // ── 1. a programme-scoped request with its outputs, ready for the definition ────────
    let (status, created) = running
        .invoke(
            "project_requests.create",
            TOKEN,
            json!({
                "external_ref": format!("PROG-{}", Uuid::now_v7().simple()),
                "external_origin": "test",
                "payload": {"title": "Transformation programme"},
                "objective": "Deliver the transformation programme",
                "size_estimate": "m",
                "complexity": "moderate",
                "autonomy": "assist",
                "outputs": [
                    {"title": "Business case", "note": "one page"},
                    {"title": "Delivery plan", "note": ""}
                ],
                "stage": "proposed",
                "scope_kind": "programme",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create the programme request: {created}");
    let request_out = output(&created).clone();
    let request_id: Uuid = request_out["id"]
        .as_str()
        .expect("request id")
        .parse()
        .expect("request uuid");
    assert_eq!(request_out["scope_kind"], "programme", "{request_out}");
    assert_eq!(request_out["status"], "draft", "{request_out}");
    assert_eq!(request_out["stage"], "proposed", "{request_out}");
    assert!(request_out["scope_id"].is_null(), "{request_out}");

    // ── 2. the manager seat conversation anchored to the request ─────────────────────────
    let (status, conversation_body) = running
        .http(
            Method::POST,
            "/api/copilot/conversations",
            Some(TOKEN),
            &[],
            Some(json!({
                "title": "Transformation programme intake",
                "subject_kind": "project_request",
                "subject_id": request_id,
                "position_id": fx.seat,
            })),
        )
        .await;
    assert_eq!(
        status, 201,
        "create the seat conversation: {conversation_body}"
    );
    let conversation = Uuid::parse_str(conversation_body["id"].as_str().expect("conversation id"))
        .expect("conversation uuid");

    // ── 3. definition_start convenes the programme definition panel ──────────────────────
    let (status, started) = running
        .invoke(
            "project_requests.definition_start",
            TOKEN,
            json!({"id": request_id.to_string(), "list_id": list_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "project_requests.definition_start: {started}");
    let start = output(&started).clone();
    let meeting_id_text = start["meeting_id"].as_str().expect("meeting id").to_owned();
    let meeting_id: Uuid = meeting_id_text.parse().expect("meeting uuid");
    assert_eq!(start["meeting_type_key"], "programme_definition", "{start}");
    assert_eq!(
        start["manager_binding_id"],
        json!(fx.programme_binding.to_string()),
        "the programme manager binding convenes the definition: {start}"
    );
    let panel = start["panel"].as_array().expect("panel");
    let panel_roles: Vec<&str> = panel
        .iter()
        .filter_map(|member| member["role"].as_str())
        .collect();
    assert_eq!(
        panel_roles,
        [
            "business_analyst",
            "solution_architect",
            "benefits_manager",
            "risk_manager"
        ],
        "the deterministic programme panel for size m / complexity moderate: {start}"
    );
    let mut run_ids: Vec<Uuid> = Vec::with_capacity(panel.len());
    for member in panel {
        let run_id: Uuid = member["run_id"]
            .as_str()
            .expect("panel run id")
            .parse()
            .expect("run uuid");
        run_ids.push(run_id);
    }
    let (meeting_status, meeting_key): (String, String) = sqlx::query_as(
        "SELECT m.status, t.key
           FROM meeting m
           JOIN meeting_type t ON t.id = m.meeting_type_id AND t.tenant_id = m.tenant_id
          WHERE m.tenant_id = $1 AND m.id = $2",
    )
    .bind(fx.tenant_id)
    .bind(meeting_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the programme definition meeting");
    assert_eq!(meeting_status, "scheduled");
    assert_eq!(meeting_key, "programme_definition");

    // ── 4. the stub provider answers, the worker drains the bound runs ──────────────────
    for _ in &run_ids {
        model.text("Expert contribution draft");
    }
    for run_id in &run_ids {
        conveyor_server::worker::run_kind(
            &fx.pg.runtime,
            &worker_config,
            None,
            fx.tenant,
            "run.execute",
            &json!({"run_id": run_id.to_string()}),
        )
        .await
        .expect("the worker drains the panel run");
        let (status, class, message): (String, Option<String>, Option<String>) = sqlx::query_as(
            "SELECT status, error_class, error_message FROM run
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(fx.tenant_id)
        .bind(*run_id)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("read the executed run");
        assert_eq!(
            status, "succeeded",
            "run {run_id} succeeds under the stub provider: {class:?} {message:?}"
        );
        let documents: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM document
              WHERE tenant_id = $1 AND meta->>'run_id' = $2",
        )
        .bind(fx.tenant_id)
        .bind(run_id.to_string())
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("count the contribution documents");
        assert_eq!(documents, 1, "run {run_id} wrote one draft document");
    }

    // ── 5. definition_synthesize: programme assets, pending approval, outputs ───────────
    let (status, synthesized) = running
        .invoke(
            "project_requests.definition_synthesize",
            TOKEN,
            json!({"id": request_id.to_string()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 201,
        "project_requests.definition_synthesize: {synthesized}"
    );
    let synth = output(&synthesized).clone();
    let approval_id: Uuid = synth["approval_id"]
        .as_str()
        .expect("definition approval id")
        .parse()
        .expect("approval uuid");
    assert_eq!(synth["approval_status"], "pending", "{synth}");
    assert_eq!(
        synth["outputs"],
        json!(["Business case", "Delivery plan"]),
        "{synth}"
    );
    let asset_kinds: Vec<&str> = synth["assets"]
        .as_array()
        .expect("assets")
        .iter()
        .filter_map(|asset| asset["kind"].as_str())
        .collect();
    assert_eq!(
        asset_kinds,
        [
            "programme_brief",
            "blueprint",
            "benefits_strategy",
            "risk_strategy"
        ],
        "the default definition assets for the programme panel: {synth}"
    );
    let contributions = synth["contributions"].as_array().expect("contributions");
    assert_eq!(contributions.len(), 4);
    assert!(
        contributions
            .iter()
            .all(|row| row["contributed"] == true && row["run_status"] == "succeeded"),
        "every expert contribution was collected: {contributions:?}"
    );
    assert_eq!(synth["definition_surface"]["kind"], "definition");
    assert_eq!(
        synth["definition_surface"]["subject_kind"],
        "project_request"
    );

    // ── 6. approvals.decide by the distinct reviewer, then approve → promote ───────────
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            REVIEWER_TOKEN,
            json!({
                "approval_id": approval_id.to_string(),
                "decision": "approve",
                "note": "The programme definition is approved",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.decide: {decided}");
    assert_eq!(output(&decided)["status"], "approved", "{decided}");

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
    assert_eq!(status, 200, "project_requests.approve: {approved}");
    assert_eq!(output(&approved)["status"], "approved", "{approved}");
    assert_eq!(output(&approved)["stage"], "accepted", "{approved}");

    // CD-5.5: an approved programme request is locked — 409 `request_not_editable` before the
    // version comparison, so a stale If-Match is 409 too, not 412.
    let approved_version = output(&approved)["version"]
        .as_i64()
        .expect("the approved request version");
    for if_match in [format!("\"{approved_version}\""), "\"1\"".to_owned()] {
        let (status, body) = running
            .invoke(
                "project_requests.update",
                TOKEN,
                json!({
                    "id": request_id.to_string(),
                    "objective": "Edited after approval",
                }),
                Some(if_match.as_str()),
                None,
                None,
            )
            .await;
        assert_eq!(
            status, 409,
            "updating an approved programme request (If-Match {if_match}): {body}"
        );
        assert_eq!(body["type"], "request_not_editable", "{body}");
    }

    let (status, promoted) = running
        .invoke(
            "project_requests.promote",
            TOKEN,
            json!({
                "id": request_id.to_string(),
                "title": "Transformation programme",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "project_requests.promote: {promoted}");
    let promoted_out = output(&promoted).clone();
    assert_eq!(promoted_out["scope_kind"], "programme", "{promoted_out}");
    assert_eq!(
        promoted_out["request"]["status"], "promoted",
        "{promoted_out}"
    );
    assert_eq!(
        promoted_out["request"]["stage"], "accepted",
        "{promoted_out}"
    );
    assert!(
        promoted_out["project_id"].is_null(),
        "a programme promotion names no project: {promoted_out}"
    );
    assert!(
        promoted_out["project_key"].is_null(),
        "a programme promotion names no project key: {promoted_out}"
    );
    let programme_id_text = promoted_out["scope_id"]
        .as_str()
        .expect("programme id")
        .to_owned();
    let programme_uuid: Uuid = programme_id_text.parse().expect("programme uuid");
    assert_eq!(
        promoted_out["request"]["scope_id"],
        json!(programme_id_text.as_str()),
        "{promoted_out}"
    );
    assert!(
        promoted_out["request"]["project_id"].is_null(),
        "{promoted_out}"
    );
    assert_eq!(
        promoted_out["request"]["outputs"],
        json!([
            {"title": "Business case", "note": "one page"},
            {"title": "Delivery plan", "note": ""}
        ]),
        "a programme's outputs stay on the request: {promoted_out}"
    );

    // CD-5.5 after promote: the promoted request is locked too.
    let promoted_request_version = promoted_out["request"]["version"]
        .as_i64()
        .expect("the promoted request version");
    let promoted_if_match = format!("\"{promoted_request_version}\"");
    let (status, body) = running
        .invoke(
            "project_requests.update",
            TOKEN,
            json!({
                "id": request_id.to_string(),
                "objective": "Edited after promotion",
            }),
            Some(promoted_if_match.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "updating a promoted programme request: {body}");
    assert_eq!(body["type"], "request_not_editable", "{body}");

    // ── 7. read back the request, the programme row, its ceiling and deliverables ───────
    let (status, fetched) = running
        .invoke(
            "project_requests.get",
            TOKEN,
            json!({"id": request_id.to_string()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "project_requests.get: {fetched}");
    let fetched = output(&fetched);
    assert_eq!(fetched["status"], "promoted", "{fetched}");
    assert_eq!(fetched["stage"], "accepted", "{fetched}");
    assert_eq!(fetched["scope_kind"], "programme", "{fetched}");
    assert_eq!(
        fetched["scope_id"],
        json!(programme_id_text.as_str()),
        "{fetched}"
    );
    assert!(fetched["project_id"].is_null(), "{fetched}");
    assert_eq!(
        fetched["outputs"],
        json!([
            {"title": "Business case", "note": "one page"},
            {"title": "Delivery plan", "note": ""}
        ]),
        "the request keeps its outputs after programme promotion: {fetched}"
    );
    let (status, programme_view) = running
        .invoke(
            "programmes.get",
            TOKEN,
            json!({"id": programme_id_text.as_str()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "programmes.get: {programme_view}");
    assert_eq!(
        output(&programme_view)["name"],
        "Transformation programme",
        "{programme_view}"
    );
    let (programme_name, ceiling): (String, Option<String>) = sqlx::query_as(
        "SELECT name, autonomy_ceiling FROM programme WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.tenant_id)
    .bind(programme_uuid)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("read the promoted programme");
    assert_eq!(programme_name, "Transformation programme");
    assert_eq!(
        ceiling.as_deref(),
        Some("assist"),
        "promote writes the request's autonomy ceiling onto the programme"
    );
    let deliverables: i64 =
        sqlx::query_scalar("SELECT count(*) FROM project_deliverable WHERE tenant_id = $1")
            .bind(fx.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count deliverables");
    assert_eq!(
        deliverables, 0,
        "programme promotion writes no project deliverables"
    );

    // The definition assets carry the request's outputs in their bodies.
    let asset_bodies: Vec<(String, String)> = sqlx::query_as(
        "SELECT kind, body FROM governed_asset
          WHERE tenant_id = $1
            AND meta->>'role' = 'definition_asset'
            AND meta->>'project_request_id' = $2
          ORDER BY kind",
    )
    .bind(fx.tenant_id)
    .bind(request_id.to_string())
    .fetch_all(&fx.pg.super_pool)
    .await
    .expect("read the definition assets");
    assert_eq!(
        asset_bodies
            .iter()
            .map(|(kind, _)| kind.as_str())
            .collect::<Vec<_>>(),
        [
            "benefits_strategy",
            "blueprint",
            "programme_brief",
            "risk_strategy"
        ]
    );
    for (kind, body) in &asset_bodies {
        assert!(
            body.contains("Business case") && body.contains("Delivery plan"),
            "the {kind} definition asset carries the request outputs: {body}"
        );
    }

    // The manager seat's prompt facts show the promoted request's outputs and stage.
    let seat = {
        let mut tx = begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the seat read");
        let seat = resolve_conversation_seat_tx(&mut tx, fx.tenant, fx.seat)
            .await
            .expect("resolve the manager seat");
        tx.commit().await.expect("commit the seat read");
        seat
    };
    let compiled =
        conveyor_actions::prompt::compile_for_seat(&fx.pg.runtime, fx.tenant, conversation, &seat)
            .await
            .expect("the manager seat prompt compiles after the programme promote");
    let seat_text = &compiled.prompt.text;
    for expected in [
        "objective: Deliver the transformation programme",
        "size_estimate: m",
        "complexity: moderate",
        "autonomy: assist",
        "outputs: Business case, Delivery plan",
        "stage: accepted",
    ] {
        assert!(
            seat_text.contains(expected),
            "the manager seat facts show {expected:?}: {seat_text}"
        );
    }

    // The promoted programme's definition surface lists the request's definition assets.
    let (_turn, programme_definition_surface_id) = turn_showing_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "definition",
        "programme",
        programme_uuid,
    )
    .await;
    assert_eq!(
        programme_definition_surface_id,
        format!("definition:programme:{programme_uuid}")
    );
    let (status, hydrated) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{hydrated}");
    let programme_definition_text = hydrated["surface"]["document"].to_string();
    for title in [
        "Programme brief",
        "Blueprint",
        "Benefits strategy",
        "Risk strategy",
    ] {
        assert!(
            programme_definition_text.contains(title),
            "the promoted programme definition surface lists {title:?}: \
             {programme_definition_text}"
        );
    }

    // D93: no cross-seat message path was written anywhere in the programme journey.
    assert_eq!(
        message_counts(&fx.pg, fx.tenant_id).await,
        (0, 0),
        "the whole programme journey writes zero message and message_thread rows"
    );
}

#[test]
fn convener_meta_matches_the_wiring_script_shape_and_tolerates_padding() {
    let project_types = declared_convener_types("project_manager");
    let programme_types = declared_convener_types("programme_manager");
    assert_eq!(project_types, json!(["project_definition"]));
    assert_eq!(programme_types, json!(["programme_definition"]));

    // The shape the wiring script writes (`meta.convener_meeting_types` as a JSON array of
    // trimmed meeting-type keys) is accepted by the store's convener check.
    let script_shapes = [
        (
            json!({"convener_meeting_types": project_types.clone()}),
            "project_definition",
        ),
        (
            json!({"convener_meeting_types": programme_types.clone()}),
            "programme_definition",
        ),
        // Hand-written padded meta: stored entries compare trimmed (CD-5.7).
        (
            json!({"convener_meeting_types": [" project_definition "]}),
            "project_definition",
        ),
        (
            json!({"convener_meeting_types": ["  programme_definition  "]}),
            "programme_definition",
        ),
        // A padded meeting-type key on the looked-up side compares trimmed too (CD-5.7).
        (
            json!({"convener_meeting_types": project_types.clone()}),
            " project_definition ",
        ),
        (
            json!({"convener_meeting_types": programme_types.clone()}),
            "programme_definition ",
        ),
    ];
    for (meta, key) in &script_shapes {
        assert!(
            binding_convenes(meta, key),
            "binding_convenes accepts {meta} for {key:?}"
        );
    }

    // A name for another meeting type never convenes, padded or not.
    assert!(!binding_convenes(
        &json!({"convener_meeting_types": project_types}),
        "programme_definition"
    ));
    assert!(!binding_convenes(
        &json!({"convener_meeting_types": [" programme_definition "]}),
        "project_definition"
    ));
}
