//! Work-package organisation end to end (conveyor#2679).
//!
//! Proves the work-package team, definition authoring and close chain on the existing conveyor
//! fabric: six work_package-scoped seats bound to six role bindings with RACI and co-assignment;
//! a project-scoped cardless workflow run authoring the spec, task list and tasks before DoR
//! while a card-scoped run stays `422 work_package_dor_unmet`, then the handoff through
//! `cards.assign` after the DoR is ready; typed task ownership, status and blocker; and the
//! laya -> independent reviewer agent -> human `card_done` close chain.
//!
//! Run: `cargo test -p conveyor-actions --test work_package_e2e`.

use crate::support;

use conveyor_actions::Precondition;
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store::begin_scoped;
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx,
    job_create_tx, job_release_publish_tx,
};
use serde_json::{Value, json};
use support::work_package::*;
use uuid::Uuid;

const SIX_ROLES: [(&str, &str); 6] = [
    ("project_manager", "project_management"),
    ("product_owner", "analysis"),
    ("architect", "architecture"),
    ("backend_engineer", "development"),
    ("qa_engineer", "testing"),
    ("reviewer", "testing"),
];

struct OrgBase {
    industry: Uuid,
    department: Uuid,
}

struct RoleBinding {
    job_id: Uuid,
    binding_id: Uuid,
    agent_id: Uuid,
}

async fn org_base(pg: &support::Pg, seeded: &support::Seeded) -> OrgBase {
    let nonce = Uuid::now_v7().simple().to_string();
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the organisation base");
    let industry = industry_create_tx(
        &mut tx,
        seeded.tenant,
        &NewIndustry {
            key: format!("wp-ind-{nonce}"),
            name: "Work package".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("the work-package industry");
    let department_name = format!("wp-delivery-{nonce}");
    let department = conveyor_store::actions::department_create(
        &mut tx,
        seeded.tenant,
        &conveyor_store::actions::NewDepartment {
            name: &department_name,
            parent_id: None,
            industry_id: Some(industry.id),
            ordinal: Some(1),
            is_primary: true,
        },
    )
    .await
    .expect("the work-package department");
    tx.commit().await.expect("commit the organisation base");
    OrgBase {
        industry: industry.id,
        department: department.id,
    }
}

/// One role agent, its job/release and one active job binding pinning that agent.
async fn seed_role_binding(
    pg: &support::Pg,
    seeded: &support::Seeded,
    base: &OrgBase,
    role: &str,
    capability_code: &str,
) -> RoleBinding {
    let _principal =
        support::work_package::seed_role_agent(pg, seeded, role, capability_code).await;
    let nonce = Uuid::now_v7().simple().to_string();
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the role binding");
    let (agent_id, capability_id): (Uuid, Uuid) = sqlx::query_as(
        "SELECT id, capability_id FROM capability_agent
          WHERE tenant_id = $1 AND key = $2",
    )
    .bind(seeded.tenant_id)
    .bind(role)
    .fetch_one(&mut *tx)
    .await
    .expect("the seeded role agent");
    let job = job_create_tx(
        &mut tx,
        seeded.tenant,
        &NewJob {
            job_key: format!("wp_{role}"),
            industry_id: base.industry,
            family: "delivery".to_owned(),
            title: format!("Work package {role}"),
            status: "active".to_owned(),
            definition: json!({
                "executor_kind": "internal_agent",
                "charter": format!("work-package role {role}"),
            }),
            meta: json!({ "nonce": nonce }),
            departments: vec![PlacementIn {
                department_id: base.department,
                ordinal: 1,
                is_primary: true,
            }],
        },
    )
    .await
    .expect("the role job");
    let release = job_release_publish_tx(&mut tx, seeded.tenant, job.id)
        .await
        .expect("the role release");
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
            meta: json!({"limits": {"cost_budget_usd": 1.0}}),
            status: BindingStatus::Active,
        },
        &Registry::builtin(),
    )
    .await
    .expect("the active role binding");
    tx.commit().await.expect("commit the role binding");
    RoleBinding {
        job_id: job.id,
        binding_id: binding.id,
        agent_id,
    }
}

async fn project_of_board(pg: &support::Pg, seeded: &support::Seeded, board: &str) -> Uuid {
    let board_id = Uuid::parse_str(board).expect("board id");
    sqlx::query_scalar("SELECT project_id FROM board WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(board_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the board's project")
}

async fn card_version(pg: &support::Pg, seeded: &support::Seeded, card: &str) -> i64 {
    let card_id = Uuid::parse_str(card).expect("card id");
    sqlx::query_scalar("SELECT version FROM card WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(card_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the card version")
}

async fn update_task(
    pg: &support::Pg,
    seeded: &support::Seeded,
    input: Value,
    version: i64,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    call(
        pg,
        seeded,
        request_with(
            seeded.user_id,
            "tasks.update",
            input,
            Some(Precondition::Version(version)),
        ),
    )
    .await
}

async fn link_work_package(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: Uuid,
    card: &str,
) -> Uuid {
    let linked = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "wbs.create",
            json!({
                "project_id": project,
                "kind": "work_package",
                "title": "Ship the work package",
                "card_id": card,
            }),
        ),
    )
    .await
    .expect("link the work-package node");
    assert_eq!(linked.status, 201, "{}", linked.body);
    Uuid::parse_str(&text(output(&linked.body), "id")).expect("work-package node id")
}

async fn activate_seat(pg: &support::Pg, seeded: &support::Seeded, seat: &Value) -> String {
    let id = text(seat, "id");
    let version = seat["version"].as_i64().expect("seat version");
    let active = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "positions.update",
            json!({ "id": id, "version": version, "status": "active" }),
        ),
    )
    .await
    .expect("activate the seat");
    assert_eq!(active.status, 200, "{}", active.body);
    assert_eq!(output(&active.body)["status"], "active");
    id
}

async fn create_seat(
    pg: &support::Pg,
    seeded: &support::Seeded,
    scope_kind: &str,
    scope_id: Uuid,
    title: &str,
    job_id: Option<Uuid>,
    binding_id: Option<Uuid>,
) -> Value {
    let mut input = json!({
        "chain": "change",
        "scope_kind": scope_kind,
        "scope_id": scope_id,
        "title": title,
    });
    if let Some(job_id) = job_id {
        input["job_id"] = json!(job_id);
    }
    if let Some(binding_id) = binding_id {
        input["binding_id"] = json!(binding_id);
    }
    let created = call(
        pg,
        seeded,
        request(seeded.user_id, "positions.create", input),
    )
    .await
    .expect("positions.create");
    assert_eq!(created.status, 200, "{}", created.body);
    output(&created.body).clone()
}

fn unready_dor() -> Value {
    let mut dor = ready_dor();
    dor["small"] = json!({"met": false, "evidence": "two runs are planned"});
    dor
}

async fn published_authoring_workflow(pg: &support::Pg, seeded: &support::Seeded) -> String {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "workflows.create",
            json!({
                "key": "wp.author",
                "title": "Work-package authoring",
                "definition": {
                    "schema": 1,
                    "nodes": [
                        {
                            "id": "spec",
                            "kind": "action",
                            "action": "cards.spec_put",
                            "input_template": {
                                "card_id": "{{run.inputs.card_id}}",
                                "story_persona": "a delivery team",
                                "story_action": "the work package to carry its acceptance",
                                "story_benefit": "done is judged per scenario, not by a checkbox",
                                "feature": "{{run.inputs.feature}}",
                                "dor": "{{run.inputs.dor}}"
                            }
                        },
                        {
                            "id": "tasks",
                            "kind": "action",
                            "action": "task_lists.create",
                            "input_template": {
                                "card_id": "{{run.inputs.card_id}}",
                                "name": "Work package tasks"
                            }
                        },
                        {
                            "id": "first-task",
                            "kind": "action",
                            "action": "tasks.create",
                            "input_template": {
                                "task_list_id": "{{steps.2.output.id}}",
                                "name": "Execute the acceptance scenario"
                            }
                        }
                    ],
                    "edges": [
                        {"from": "spec", "to": "tasks"},
                        {"from": "tasks", "to": "first-task"}
                    ]
                }
            }),
        ),
    )
    .await
    .expect("workflows.create");
    assert_eq!(created.status, 201, "{}", created.body);
    let workflow = text(output(&created.body), "workflow_id");
    let published = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "workflows.publish",
            json!({ "workflow_id": workflow }),
        ),
    )
    .await
    .expect("workflows.publish");
    assert_eq!(published.status, 200, "{}", published.body);
    workflow
}

async fn seed_artifact(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the artefact fixture");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact
             (tenant_id, phase_code, plateau, artifact_kind, title)
         VALUES ($1, 'a', 'psa', 'catalog', $2)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("Work-package artefact {}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("the work-package artefact");
    tx.commit().await.expect("commit the artefact fixture");
    id
}

/// @verify=WPE2E.T1 — six work_package seats, six role bindings, RACI and co-assignment.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
// @verify=WPTEAM.1
async fn six_role_team_binds_seats_raci_and_co_assignment() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let project = project_of_board(&pg, &seeded, &board).await;
    let work_package = link_work_package(&pg, &seeded, project, &card).await;
    let base = org_base(&pg, &seeded).await;

    let mut seats = std::collections::BTreeMap::new();
    for (role, capability) in SIX_ROLES {
        let binding = seed_role_binding(&pg, &seeded, &base, role, capability).await;
        let seat = create_seat(
            &pg,
            &seeded,
            "work_package",
            work_package,
            &format!("Work package {role}"),
            Some(binding.job_id),
            Some(binding.binding_id),
        )
        .await;
        assert_eq!(seat["scope_kind"], "work_package");
        assert_eq!(seat["scope_id"], json!(work_package));
        assert_eq!(seat["job_id"], json!(binding.job_id));
        assert_eq!(seat["binding_id"], json!(binding.binding_id));
        let id = Uuid::parse_str(&activate_seat(&pg, &seeded, &seat).await).expect("seat id");
        seats.insert(role, id);
    }
    assert_eq!(seats.len(), 6);

    let listed = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "positions.list",
            json!({
                "scope_kind": "work_package",
                "scope_id": work_package,
                "status": "active",
            }),
        ),
    )
    .await
    .expect("positions.list");
    assert_eq!(listed.status, 200, "{}", listed.body);
    assert_eq!(
        output(&listed.body).as_array().map(Vec::len),
        Some(6),
        "six active work_package seats: {}",
        listed.body
    );

    let assignment = |role: &str, letter: &str| {
        let seat = *seats.get(role).expect("the role's seat");
        json!({
            "subject_kind": "work_package",
            "subject_id": work_package,
            "letter": letter,
            "position_id": seat,
        })
    };
    let plan = [
        ("project_manager", "A"),
        ("backend_engineer", "R"),
        ("product_owner", "C"),
        ("architect", "C"),
        ("qa_engineer", "I"),
        ("reviewer", "I"),
    ];
    for (role, letter) in plan {
        let assigned = call(
            &pg,
            &seeded,
            request(seeded.user_id, "raci.assign", assignment(role, letter)),
        )
        .await
        .unwrap_or_else(|error| panic!("raci.assign {role} {letter}: {error:?}"));
        assert_eq!(assigned.status, 200, "{}", assigned.body);
        assert_eq!(output(&assigned.body)["letter"], letter);
        assert_eq!(
            output(&assigned.body)["position_id"],
            json!(seats.get(role).expect("the role's seat"))
        );
    }

    let matrix = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "raci.matrix",
            json!({"subject_kind": "work_package", "subject_id": work_package}),
        ),
    )
    .await
    .expect("raci.matrix");
    assert_eq!(matrix.status, 200, "{}", matrix.body);
    assert_eq!(
        output(&matrix.body)["positions"].as_array().map(Vec::len),
        Some(6)
    );
    assert_eq!(output(&matrix.body)["rows"][0]["complete"], true);

    let co_assigned = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "collaboration.request",
            json!({
                "kind": "co_assignment",
                "from_position_id": seats.get("project_manager").expect("PM seat"),
                "to_position_id": seats.get("backend_engineer").expect("developer seat"),
                "subject_kind": "work_package",
                "subject_id": work_package,
                "card_id": card,
            }),
        ),
    )
    .await
    .expect("a co-assignment between bound work_package seats");
    assert_eq!(co_assigned.status, 200, "{}", co_assigned.body);
    assert_eq!(output(&co_assigned.body)["kind"], "co_assignment");
    assert_eq!(
        output(&co_assigned.body)["to_position_id"],
        json!(seats.get("backend_engineer").expect("developer seat"))
    );
    let request_id = text(output(&co_assigned.body), "id");
    let answered = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "collaboration.answer",
            json!({"id": request_id, "verdict": "accept"}),
        ),
    )
    .await
    .expect("answer the co-assignment");
    assert_eq!(answered.status, 200, "{}", answered.body);
    assert_eq!(output(&answered.body)["verdict"], "accept");
}

/// @verify=WPE2E.T2 — project-scoped authoring before DoR, card-run refusal, handoff after DoR.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
// @verify=WPTEAM.2
async fn project_workflow_authors_before_dor_and_handoff_works_after_ready() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let project = project_of_board(&pg, &seeded, &board).await;
    let base = org_base(&pg, &seeded).await;
    let binding = seed_role_binding(&pg, &seeded, &base, "backend_engineer", "development").await;
    let artifact = seed_artifact(&pg, &seeded).await;
    let workflow = published_authoring_workflow(&pg, &seeded).await;

    // A project-scoped, cardless run names an executor capability agent and is not DoR-gated.
    let started = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "workflow_runs.start",
            json!({
                "workflow_id": workflow,
                "project_id": project,
                "inputs": {
                    "card_id": card,
                    "feature": TWO_SCENARIOS,
                    "dor": unready_dor(),
                },
                "capability_agent_id": binding.agent_id,
            }),
        ),
    )
    .await
    .expect("start the project-scoped cardless workflow run");
    assert_eq!(started.status, 201, "{}", started.body);
    assert_eq!(output(&started.body)["card_id"], Value::Null);
    assert_eq!(output(&started.body)["project_id"], json!(project));
    let run_id = Uuid::parse_str(&text(output(&started.body), "id")).expect("run id");

    for tick in 0..8 {
        conveyor_actions::workflow::node::execute_node(
            &pg.runtime,
            seeded.tenant,
            "conveyor-test",
            run_id,
        )
        .await
        .unwrap_or_else(|failure| panic!("tick {tick}: {}", failure.message));
    }
    let run_view = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "workflow_runs.get",
            json!({"run_id": run_id}),
        ),
    )
    .await
    .expect("read the project-scoped run");
    assert_eq!(run_view.status, 200, "{}", run_view.body);
    assert_eq!(output(&run_view.body)["status"], "succeeded");

    let spec = call(
        &pg,
        &seeded,
        request(seeded.user_id, "cards.spec_get", json!({"card_id": card})),
    )
    .await
    .expect("read the authored spec");
    assert_eq!(spec.status, 200, "{}", spec.body);
    assert_eq!(
        output(&spec.body)["spec"]["dor"]["small"]["met"],
        false,
        "the project-scoped run authored the unready DoR"
    );
    assert_eq!(
        output(&spec.body)["scenarios"].as_array().map(Vec::len),
        Some(2)
    );
    let spec_version = output(&spec.body)["spec"]["version"]
        .as_i64()
        .expect("spec version");

    let card_view = call(
        &pg,
        &seeded,
        request(seeded.user_id, "cards.get", json!({"id": card})),
    )
    .await
    .expect("read the card's authored checklists");
    assert_eq!(card_view.status, 200, "{}", card_view.body);
    let lists = output(&card_view.body)["task_lists"]
        .as_array()
        .expect("task lists");
    assert_eq!(lists.len(), 1, "one authored checklist: {}", card_view.body);
    assert_eq!(lists[0]["name"], "Work package tasks");
    let tasks = lists[0]["tasks"].as_array().expect("tasks");
    assert_eq!(tasks.len(), 1, "one authored task: {}", card_view.body);
    assert_eq!(tasks[0]["name"], "Execute the acceptance scenario");
    assert_eq!(tasks[0]["status"], "todo");
    assert_eq!(tasks[0]["done"], false);

    // A card-scoped root run on the same unready work package stays refused before any write.
    let refused = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "workflow_runs.start",
            json!({
                "workflow_id": workflow,
                "project_id": project,
                "card_id": card,
                "inputs": {
                    "card_id": card,
                    "feature": TWO_SCENARIOS,
                    "dor": unready_dor(),
                },
            }),
        ),
    )
    .await
    .expect_err("an unready work package refuses a card-scoped root run");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_dor_unmet");
    let card_runs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run WHERE tenant_id = $1 AND card_id = $2 AND parent_run_id IS NULL",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card).expect("card id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count card runs");
    assert_eq!(card_runs, 0, "the refused card run wrote no run row");

    // Once the DoR is ready, the handoff through cards.assign starts the card's one live root run.
    let ready = call(
        &pg,
        &seeded,
        request_with(
            seeded.user_id,
            "cards.spec_put",
            json!({
                "card_id": card,
                "story_persona": "a delivery team",
                "story_action": "the work package to carry its acceptance",
                "story_benefit": "done is judged per scenario, not by a checkbox",
                "feature": TWO_SCENARIOS,
                "dor": ready_dor(),
            }),
            Some(Precondition::Version(spec_version)),
        ),
    )
    .await
    .expect("make the DoR ready");
    assert_eq!(ready.status, 200, "{}", ready.body);

    let version = card_version(&pg, &seeded, &card).await;
    let assigned = call(
        &pg,
        &seeded,
        request_with(
            seeded.user_id,
            "cards.assign",
            json!({
                "card_id": card,
                "job_binding_id": binding.binding_id,
                "note": "Implement the authored acceptance scenario.",
                "acceptance": ["the deliverable satisfies every scenario"],
                "artifact_ids": [artifact],
            }),
            Some(Precondition::Version(version)),
        ),
    )
    .await
    .expect("hand off the ready work package");
    assert_eq!(assigned.status, 201, "{}", assigned.body);
    assert_eq!(
        output(&assigned.body)["card"]["job_binding_id"],
        json!(binding.binding_id)
    );
    assert_eq!(output(&assigned.body)["run"]["card_id"], json!(card));
    assert_eq!(output(&assigned.body)["run"]["status"], "queued");

    let live_runs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run
          WHERE tenant_id = $1 AND card_id = $2 AND parent_run_id IS NULL
            AND status IN ('queued', 'running', 'waiting_approval')",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card).expect("card id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count live card runs");
    assert_eq!(live_runs, 1, "one live root run per card");

    let version = card_version(&pg, &seeded, &card).await;
    let second = call(
        &pg,
        &seeded,
        request_with(
            seeded.user_id,
            "cards.assign",
            json!({
                "card_id": card,
                "job_binding_id": binding.binding_id,
                "note": "A second handoff while the first run is live.",
                "acceptance": ["the deliverable satisfies every scenario"],
                "artifact_ids": [artifact],
            }),
            Some(Precondition::Version(version)),
        ),
    )
    .await
    .expect_err("a second handoff while the first run is live is refused");
    assert_eq!(second.status, 409, "{}", second.detail);
    assert_eq!(second.code, "card_has_live_run");
}

/// @verify=WPE2E.T3 — typed task owner, status and blocker, with owner scope validation.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
// @verify=WPTEAM.3
async fn typed_task_owner_status_and_blocker_round_trip() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let project = project_of_board(&pg, &seeded, &board).await;
    let work_package = link_work_package(&pg, &seeded, project, &card).await;

    let project_seat =
        create_seat(&pg, &seeded, "project", project, "Project seat", None, None).await;
    let project_seat_id = Uuid::parse_str(&text(&project_seat, "id")).expect("project seat id");
    let wp_seat = create_seat(
        &pg,
        &seeded,
        "work_package",
        work_package,
        "Work-package developer seat",
        None,
        None,
    )
    .await;
    let wp_seat_id = Uuid::parse_str(&text(&wp_seat, "id")).expect("work-package seat id");

    let other_project = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "projects.create",
            json!({
                "title": format!("Other {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
        ),
    )
    .await
    .expect("create the other project");
    assert_eq!(other_project.status, 201, "{}", other_project.body);
    let other_project_id =
        Uuid::parse_str(&text(output(&other_project.body), "id")).expect("other project id");
    let foreign_seat = create_seat(
        &pg,
        &seeded,
        "project",
        other_project_id,
        "Other project seat",
        None,
        None,
    )
    .await;
    let _foreign_seat_id = activate_seat(&pg, &seeded, &foreign_seat).await;

    let list = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "task_lists.create",
            json!({"card_id": card, "name": "Delivery"}),
        ),
    )
    .await
    .expect("create the checklist");
    assert_eq!(list.status, 201, "{}", list.body);
    let list_id = text(output(&list.body), "id");

    // An open (non-active) seat is refused.
    let inactive = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "tasks.create",
            json!({
                "task_list_id": list_id,
                "name": "Inactive owner",
                "owner_position_id": project_seat_id,
            }),
        ),
    )
    .await
    .expect_err("an inactive seat cannot own a task");
    assert_eq!(inactive.status, 422, "{}", inactive.detail);
    assert_eq!(inactive.errors[0].field, "owner_position_id");

    let active_project_seat = activate_seat(&pg, &seeded, &project_seat).await;
    let _active_wp_seat = activate_seat(&pg, &seeded, &wp_seat).await;

    // A foreign project's active seat is refused by scope.
    let foreign_owner = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "tasks.create",
            json!({
                "task_list_id": list_id,
                "name": "Wrong scope",
                "owner_position_id": foreign_seat["id"],
            }),
        ),
    )
    .await
    .expect_err("a seat scoped to another project is refused");
    assert_eq!(foreign_owner.status, 422, "{}", foreign_owner.detail);
    assert_eq!(foreign_owner.errors[0].field, "owner_position_id");

    // The card's own project seat and linked work-package seat both own tasks.
    let project_owned = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "tasks.create",
            json!({
                "task_list_id": list_id,
                "name": "Project-owned",
                "owner_position_id": project_seat_id,
            }),
        ),
    )
    .await
    .expect("a project-scoped active seat owns a task on the project's card");
    assert_eq!(project_owned.status, 201, "{}", project_owned.body);
    assert_eq!(
        output(&project_owned.body)["owner_position_id"],
        json!(active_project_seat)
    );

    let created = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "tasks.create",
            json!({
                "task_list_id": list_id,
                "name": "Work-package task",
                "owner_position_id": wp_seat_id,
                "status": "in_progress",
            }),
        ),
    )
    .await
    .expect("a work_package-scoped active seat owns a task");
    assert_eq!(created.status, 201, "{}", created.body);
    let task_id = text(output(&created.body), "id");
    assert_eq!(
        output(&created.body)["owner_position_id"],
        json!(wp_seat_id)
    );
    assert_eq!(output(&created.body)["status"], "in_progress");
    assert_eq!(output(&created.body)["done"], false);
    let mut task_version = output(&created.body)["version"]
        .as_i64()
        .expect("task version");

    // Blocked requires a non-blank blocker.
    let blocked_without = update_task(
        &pg,
        &seeded,
        json!({"id": task_id, "status": "blocked"}),
        task_version,
    )
    .await
    .expect_err("a blocked task without a blocker is refused");
    assert_eq!(blocked_without.status, 422, "{}", blocked_without.detail);
    assert_eq!(blocked_without.errors[0].field, "blocker");

    let blocked_blank = update_task(
        &pg,
        &seeded,
        json!({"id": task_id, "status": "blocked", "blocker": "   "}),
        task_version,
    )
    .await
    .expect_err("a blank blocker is refused");
    assert_eq!(blocked_blank.status, 422, "{}", blocked_blank.detail);
    assert_eq!(blocked_blank.errors[0].field, "blocker");

    let blocked = update_task(
        &pg,
        &seeded,
        json!({"id": task_id, "status": "blocked", "blocker": "  waiting on review  "}),
        task_version,
    )
    .await
    .expect("a blocked task with a blocker");
    assert_eq!(blocked.status, 200, "{}", blocked.body);
    assert_eq!(output(&blocked.body)["status"], "blocked");
    assert_eq!(output(&blocked.body)["blocker"], "waiting on review");
    assert_eq!(output(&blocked.body)["done"], false);
    task_version = output(&blocked.body)["version"]
        .as_i64()
        .expect("task version");

    // Through MCP/HTTP `done` stays in sync with `status`.
    let done = update_task(
        &pg,
        &seeded,
        json!({"id": task_id, "status": "done"}),
        task_version,
    )
    .await
    .expect("a done task");
    assert_eq!(done.status, 200, "{}", done.body);
    assert_eq!(output(&done.body)["status"], "done");
    assert_eq!(output(&done.body)["done"], true);
    task_version = output(&done.body)["version"]
        .as_i64()
        .expect("task version");

    let reopened = update_task(
        &pg,
        &seeded,
        json!({"id": task_id, "done": false}),
        task_version,
    )
    .await
    .expect("a reopened task");
    assert_eq!(reopened.status, 200, "{}", reopened.body);
    assert_eq!(output(&reopened.body)["status"], "todo");
    assert_eq!(output(&reopened.body)["done"], false);
    task_version = output(&reopened.body)["version"]
        .as_i64()
        .expect("task version");

    let legacy_done = update_task(
        &pg,
        &seeded,
        json!({"id": task_id, "done": true}),
        task_version,
    )
    .await
    .expect("legacy done true");
    assert_eq!(legacy_done.status, 200, "{}", legacy_done.body);
    assert_eq!(output(&legacy_done.body)["status"], "done");
    assert_eq!(output(&legacy_done.body)["done"], true);
    task_version = output(&legacy_done.body)["version"]
        .as_i64()
        .expect("task version");

    // Explicit null clears the owner; absent leaves it unchanged.
    let cleared = update_task(
        &pg,
        &seeded,
        json!({"id": task_id, "owner_position_id": null}),
        task_version,
    )
    .await
    .expect("clear the owner");
    assert_eq!(cleared.status, 200, "{}", cleared.body);
    assert!(output(&cleared.body).get("owner_position_id").is_none());
    task_version = output(&cleared.body)["version"]
        .as_i64()
        .expect("task version");

    let kept = update_task(
        &pg,
        &seeded,
        json!({"id": task_id, "name": "Work-package task (renamed)"}),
        task_version,
    )
    .await
    .expect("rename without naming the owner");
    assert_eq!(kept.status, 200, "{}", kept.body);
    assert!(output(&kept.body).get("owner_position_id").is_none());
}

/// @verify=WPE2E.T4 — laya accepts, independent reviewer agent recommends, human approves, done.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn work_package_closes_through_laya_reviewer_agent_and_human() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIOS, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["the-first-part", "the-second-part"]).await;
    for scenario in ["the-first-part", "the-second-part"] {
        record_runner_step(&pg, &seeded, &card, &run, scenario).await;
    }

    let gate = request_scenario_gate(
        &pg,
        &seeded,
        &card,
        json!([
            {"scenario": "the-first-part", "run_id": run.clone()},
            {"scenario": "the-second-part", "run_id": run.clone()},
        ]),
    )
    .await
    .expect("open the card_done gate");
    assert_eq!(gate.status, 200, "{}", gate.body);
    let gate_id = text(output(&gate.body), "id");

    // 1. The digest-bound laya decision accepts the gate.
    seed_laya_decision(&pg, &seeded, &gate_id, "accepted").await;

    // 2. The independent reviewer agent's approve is recorded, not a resolution.
    approve_as_reviewer_agent(&pg, &seeded, &gate_id).await;
    let pending: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2::uuid")
            .bind(seeded.tenant_id)
            .bind(&gate_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the pending approval");
    assert_eq!(pending, "pending");

    // 3. A human decides the gate and the card moves to done.
    let human = support::reviewer_id(&pg).await;
    let decided = call(
        &pg,
        &seeded,
        request(
            human,
            "approvals.decide",
            json!({
                "approval_id": gate_id,
                "decision": "approve",
                "note": "the Definition of Done is met",
            }),
        ),
    )
    .await
    .expect("the human approval");
    assert_eq!(decided.status, 200, "{}", decided.body);
    assert_eq!(output(&decided.body)["status"], "approved");

    let version = card_version(&pg, &seeded, &card).await;
    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("the card closes through the chain");
    assert_eq!(moved.status, 200, "{}", moved.body);
    assert_eq!(output(&moved.body)["list_id"], done);

    let view = call(
        &pg,
        &seeded,
        request(seeded.user_id, "cards.get", json!({"id": card})),
    )
    .await
    .expect("read the closed card");
    assert_eq!(view.status, 200, "{}", view.body);
    let dod = output(&view.body)["work_package_spec"]["dod"]
        .as_array()
        .expect("the DoD rows");
    assert_eq!(dod.len(), 2);
    assert!(
        dod.iter().all(|row| row["verified"] == true),
        "every scenario is verified: {}",
        view.body
    );
}
