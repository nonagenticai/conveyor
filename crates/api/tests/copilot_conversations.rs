//! S2 unit 2.1 — conversation subject/seat routes and the askable-agent roster.
//!
//! `crates/api/src/copilot/conversations.rs` exposes the subject/seat create, the filtered list
//! with its `(updated_at, id)` cursor, the single read and `GET /api/copilot/agents`. These tests
//! prove the wire shapes and the typed refusals against a real tenant with real positions,
//! bindings, releases and capability agents.
//!
//! `cargo test -p conveyor-api --test copilot_conversations`.

use crate::copilot;

use conveyor_domain::TenantId;
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store::actions::{NewDepartment, department_create};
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

/// One tenant with a seeded project and three live positions:
/// `conversational` (active `internal_agent` binding), `procedure` (active `procedure` binding)
/// and `unbound` (draft binding — present but not active).
struct Fixture {
    pg: copilot::support::Pg,
    tenant_id: Uuid,
    project: Uuid,
    conversational: Uuid,
    procedure: Uuid,
    unbound: Uuid,
}

async fn create_position(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    title: &str,
    job_id: Uuid,
    binding_id: Uuid,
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
            holder_user_id: None,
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
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'CONV', 'Conversations')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("project");

    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status) VALUES ($1, 'delivery', 'Delivery', 'active')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("capability");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent (tenant_id, capability_id, key, status, model_ref, role)
         VALUES ($1, $2, 'implementation', 'active', 'router/medium', 'tool_agent') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(capability)
    .fetch_one(&pg.super_pool)
    .await
    .expect("capability agent");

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
            job_key: "backend_engineer".to_owned(),
            industry_id: industry.id,
            family: "engineering".to_owned(),
            title: "Backend engineer".to_owned(),
            status: "active".to_owned(),
            definition: json!({
                "charter": "Answer questions with evidence.",
                "capability": "delivery",
                "limits": {"max_iterations": 12},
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
            key: "seat_conversation".to_owned(),
            title: "Seat conversation".to_owned(),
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
        Some(conversational),
    )
    .await;
    let unbound = create_position(
        &mut tx,
        tenant,
        "Unbound seat",
        job.id,
        draft_binding.id,
        Some(procedure),
    )
    .await;
    tx.commit().await.expect("commit fixture");

    Fixture {
        pg,
        tenant_id: seeded.tenant_id,
        project,
        conversational,
        procedure,
        unbound,
    }
}

async fn create(running: &copilot::support::Running, body: Value) -> (u16, Value) {
    running
        .http(
            reqwest::Method::POST,
            "/api/copilot/conversations",
            Some(TOKEN),
            &[],
            Some(body),
        )
        .await
}

async fn create_ok(running: &copilot::support::Running, body: Value) -> Value {
    let (status, body) = create(running, body).await;
    assert_eq!(status, 201, "create conversation: {body}");
    body
}

fn id(body: &Value) -> String {
    body["id"].as_str().expect("id").to_owned()
}

fn listed_ids(body: &Value) -> Vec<String> {
    body["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| item["id"].as_str().expect("item id").to_owned())
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn creating_a_conversation_with_a_subject_and_seat_returns_both_bindings() {
    let fx = fixture().await;
    let running = copilot::support::Running::start(&fx.pg).await;

    let body = create_ok(
        &running,
        json!({
            "title": "Ask the programme manager",
            "subject_kind": "project",
            "subject_id": fx.project,
            "position_id": fx.conversational,
        }),
    )
    .await;

    assert_eq!(body["title"], "Ask the programme manager");
    assert_eq!(body["subject_kind"], "project");
    assert_eq!(body["subject_id"], json!(fx.project));
    assert_eq!(body["position_id"], json!(fx.conversational));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_invalid_subject_or_seat_is_refused_with_a_typed_code() {
    let fx = fixture().await;
    let running = copilot::support::Running::start(&fx.pg).await;

    // An incomplete subject pair.
    let (status, body) = create(&running, json!({"subject_kind": "project"})).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "conversation_invalid_subject", "{body}");

    // A kind outside the closed vocabulary.
    let (status, body) = create(
        &running,
        json!({"subject_kind": "planet", "subject_id": fx.project}),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "conversation_invalid_subject", "{body}");

    // A subject row that does not exist in this tenant.
    let (status, body) = create(
        &running,
        json!({"subject_kind": "project", "subject_id": Uuid::now_v7()}),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "conversation_invalid_subject", "{body}");

    // A seat that does not exist.
    let (status, body) = create(&running, json!({"position_id": Uuid::now_v7()})).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "seat_not_found", "{body}");

    // A position whose binding is not active.
    let (status, body) = create(&running, json!({"position_id": fx.unbound})).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "seat_not_bound", "{body}");

    // A position bound to a procedure executor.
    let (status, body) = create(&running, json!({"position_id": fx.procedure})).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "seat_not_conversational", "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn listing_conversations_filters_by_subject_and_seat() {
    let fx = fixture().await;
    let other_project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'OTHER', 'Other')
         RETURNING id",
    )
    .bind(fx.tenant_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("other project");
    let running = copilot::support::Running::start(&fx.pg).await;

    let c1 = create_ok(
        &running,
        json!({
            "subject_kind": "project",
            "subject_id": fx.project,
            "position_id": fx.conversational,
        }),
    )
    .await;
    let c2 = create_ok(
        &running,
        json!({"subject_kind": "project", "subject_id": fx.project}),
    )
    .await;
    let c3 = create_ok(
        &running,
        json!({
            "subject_kind": "project",
            "subject_id": other_project,
            "position_id": fx.conversational,
        }),
    )
    .await;

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!(
                "/api/copilot/conversations?subject_kind=project&subject_id={}",
                fx.project
            ),
            Some(TOKEN),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let ids = listed_ids(&body);
    assert_eq!(ids.len(), 2, "{body}");
    assert!(
        ids.contains(&id(&c1)) && ids.contains(&id(&c2)),
        "the project's two conversations: {ids:?}"
    );

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!(
                "/api/copilot/conversations?subject_kind=project&subject_id={}&position_id={}",
                fx.project, fx.conversational
            ),
            Some(TOKEN),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(listed_ids(&body), vec![id(&c1)], "{body}");

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!(
                "/api/copilot/conversations?position_id={}",
                fx.conversational
            ),
            Some(TOKEN),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let ids = listed_ids(&body);
    assert_eq!(ids.len(), 2, "{body}");
    assert!(
        ids.contains(&id(&c1)) && ids.contains(&id(&c3)),
        "the seat's two conversations: {ids:?}"
    );

    // An unknown subject kind is the same typed refusal as on create.
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/copilot/conversations?subject_kind=planet",
            Some(TOKEN),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "conversation_invalid_subject", "{body}");

    // A partial cursor is a 400, not a silently ignored bounds check.
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/copilot/conversations?before_id=00000000-0000-0000-0000-000000000001",
            Some(TOKEN),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["type"], "bad_request", "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn listing_conversations_pages_with_the_updated_at_cursor() {
    let fx = fixture().await;
    let running = copilot::support::Running::start(&fx.pg).await;

    let mut created = Vec::new();
    for title in ["first", "second", "third"] {
        let body = create_ok(
            &running,
            json!({
                "title": title,
                "subject_kind": "project",
                "subject_id": fx.project,
            }),
        )
        .await;
        created.push(id(&body));
    }

    let mut seen: Vec<String> = Vec::new();
    let mut path = format!(
        "/api/copilot/conversations?subject_kind=project&subject_id={}&limit=1",
        fx.project
    );
    for step in 0..3 {
        let (status, body) = running
            .http(reqwest::Method::GET, &path, Some(TOKEN), &[], None)
            .await;
        assert_eq!(status, 200, "{body}");
        let items = body["items"].as_array().expect("items");
        assert_eq!(items.len(), 1, "page {step}: {body}");
        seen.push(items[0]["id"].as_str().expect("item id").to_owned());
        let next = &body["next_before"];
        if step < 2 {
            let updated_at = next["updated_at"].as_str().expect("next updated_at");
            let before_id = next["id"].as_str().expect("next id");
            path = format!(
                "/api/copilot/conversations?subject_kind=project&subject_id={}&limit=1&before_updated_at={}&before_id={before_id}",
                fx.project,
                updated_at.replace('+', "%2B").replace(':', "%3A"),
            );
        } else {
            assert!(next.is_null(), "the last page carries no cursor: {body}");
        }
    }
    created.sort();
    seen.sort();
    assert_eq!(seen, created, "the cursor visits every conversation once");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reading_one_conversation_returns_it_or_a_404() {
    let fx = fixture().await;
    let running = copilot::support::Running::start(&fx.pg).await;
    let created = create_ok(
        &running,
        json!({
            "title": "Read me",
            "subject_kind": "project",
            "subject_id": fx.project,
            "position_id": fx.conversational,
        }),
    )
    .await;

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/copilot/conversations/{}", id(&created)),
            Some(TOKEN),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["id"], created["id"]);
    assert_eq!(body["title"], "Read me");
    assert_eq!(body["subject_kind"], "project");
    assert_eq!(body["subject_id"], json!(fx.project));
    assert_eq!(body["position_id"], json!(fx.conversational));

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/copilot/conversations/{}", Uuid::now_v7()),
            Some(TOKEN),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "not_found", "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn conversations_are_private_to_their_user() {
    let fx = fixture().await;
    copilot::member(&fx.pg, fx.tenant_id, "dave", "viewer").await;
    let running = copilot::support::Running::start(&fx.pg).await;

    let alice_conversation = create_ok(
        &running,
        json!({
            "title": "Alice's conversation",
            "subject_kind": "project",
            "subject_id": fx.project,
        }),
    )
    .await;
    let (status, dave_conversation) = running
        .http(
            reqwest::Method::POST,
            "/api/copilot/conversations",
            Some("dev:dave"),
            &[],
            Some(json!({"title": "Dave's conversation"})),
        )
        .await;
    assert_eq!(
        status, 201,
        "create dave's conversation: {dave_conversation}"
    );

    // Each list carries only the caller's own conversations.
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/copilot/conversations",
            Some(TOKEN),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(listed_ids(&body), vec![id(&alice_conversation)], "{body}");

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/copilot/conversations",
            Some("dev:dave"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(listed_ids(&body), vec![id(&dave_conversation)], "{body}");

    // Another user's conversation is the same 404 as a missing one.
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/copilot/conversations/{}", id(&alice_conversation)),
            Some("dev:dave"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "not_found", "{body}");

    // The owner still reads it.
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/copilot/conversations/{}", id(&alice_conversation)),
            Some(TOKEN),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["id"], alice_conversation["id"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_agent_roster_lists_only_conversational_seats() {
    let fx = fixture().await;
    let running = copilot::support::Running::start(&fx.pg).await;

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/copilot/agents",
            Some(TOKEN),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let agents = body["agents"].as_array().expect("agents");
    let ids: Vec<&str> = agents
        .iter()
        .map(|agent| agent["position_id"].as_str().expect("position_id"))
        .collect();
    let conversational = fx.conversational.to_string();
    let procedure = fx.procedure.to_string();
    let unbound = fx.unbound.to_string();
    assert!(ids.contains(&conversational.as_str()), "{body}");
    assert!(!ids.contains(&procedure.as_str()), "{body}");
    assert!(!ids.contains(&unbound.as_str()), "{body}");
    assert_eq!(ids.len(), 1, "{body}");

    let agent = &agents[0];
    assert_eq!(agent["title"], "Programme manager");
    assert_eq!(agent["job_key"], "backend_engineer");
    assert_eq!(agent["scope"]["kind"], "tenant");
    assert!(agent["scope"]["id"].is_null(), "{body}");
}

/// S2 unit 2.3 — the seeded `programme_manager` role resolves as a conversational seat through its
/// job key: a position that names only the job (no `binding_id`) finds the job's single active
/// `internal_agent` binding, appears on `GET /api/copilot/agents`, and accepts a conversation.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_programme_manager_job_key_seat_resolves_as_conversational() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = seeded.tenant;

    let organisation: Value = serde_json::from_str(include_str!("../../../seed/organisation.json"))
        .expect("seed/organisation.json parses");
    let seed_job = organisation["jobs"]
        .as_array()
        .expect("jobs")
        .iter()
        .find(|job| job["key"] == "programme_manager")
        .expect("seed/organisation.json declares programme_manager");
    let role_agents: Value = serde_json::from_str(include_str!("../../../seed/role-agents.json"))
        .expect("seed/role-agents.json parses");
    let role_agent = role_agents["agents"]
        .as_array()
        .expect("agents")
        .iter()
        .find(|agent| agent["key"] == "programme_manager")
        .expect("seed/role-agents.json declares programme_manager");
    let role_text = role_agents["role_text"]["programme_manager"]
        .as_str()
        .expect("programme_manager role text");
    let allowed_actions: Vec<String> =
        serde_json::from_value(role_agent["allowed_actions"].clone())
            .expect("programme_manager allowed_actions");

    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'program_management', 'Programme management', 'active')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("capability");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, params,
              allowed_actions, max_iterations, timeout_secs)
         VALUES ($1, $2, 'programme_manager', 'tool_agent', 'active', $3, $4, $5, $6, 12, 300)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(capability)
    .bind(role_agent["model_ref"].as_str().expect("model_ref"))
    .bind(role_agent["prompt_ref"].as_str().expect("prompt_ref"))
    .bind(json!({"role": role_text}))
    .bind(allowed_actions)
    .fetch_one(&pg.super_pool)
    .await
    .expect("programme_manager agent");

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
            name: "project office",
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
            job_key: "programme_manager".to_owned(),
            industry_id: industry.id,
            family: seed_job["family"].as_str().expect("family").to_owned(),
            title: seed_job["title"].as_str().expect("title").to_owned(),
            status: "active".to_owned(),
            definition: seed_job["definition"].clone(),
            meta: json!({}),
            departments: vec![PlacementIn {
                department_id: department.id,
                ordinal: 1,
                is_primary: true,
            }],
        },
    )
    .await
    .expect("programme_manager job");
    let release = job_release_publish_tx(&mut tx, tenant, job.id)
        .await
        .expect("programme_manager release");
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
    .expect("programme_manager binding");
    let seat_position = position_create_tx(
        &mut tx,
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
            job_id: Some(job.id),
            parent_position_id: None,
            holder_user_id: None,
            binding_id: None,
            title: "Programme manager".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("programme_manager seat position")
    .id;
    tx.commit().await.expect("commit programme_manager seat");

    // Resolution goes through the job's single active binding (the position names no binding).
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the seat read");
    let seat =
        conveyor_store::copilot::resolve_conversation_seat_tx(&mut tx, tenant, seat_position)
            .await
            .expect("the programme_manager job-key seat resolves");
    tx.commit().await.expect("commit the seat read");
    assert_eq!(seat.position_id, seat_position);
    assert_eq!(seat.job_key, "programme_manager");
    assert_eq!(seat.binding_id, binding.id);
    assert_eq!(seat.effective_prompt_ref(), Some("agent@1"));
    assert_eq!(seat.agent_role.as_deref(), Some(role_text));

    let running = copilot::support::Running::start(&pg).await;
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/copilot/agents",
            Some(TOKEN),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let agents = body["agents"].as_array().expect("agents");
    let listed = agents
        .iter()
        .find(|agent| agent["position_id"] == json!(seat_position))
        .unwrap_or_else(|| panic!("the programme_manager seat is on the roster: {body}"));
    assert_eq!(listed["job_key"], "programme_manager", "{body}");
    assert_eq!(listed["title"], "Programme manager", "{body}");

    let (status, body) = create(&running, json!({"position_id": seat_position})).await;
    assert_eq!(status, 201, "create on the programme_manager seat: {body}");
    assert_eq!(body["position_id"], json!(seat_position), "{body}");
}
